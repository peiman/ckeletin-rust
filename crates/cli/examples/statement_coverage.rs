//! Map LLVM execution counts to Rust source statements for TEST-002.
//! This is development tooling. The application never links the parser.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Attribute, Stmt};

// llvm-cov export: line, byte column, count, has count, region entry, gap.
type Segment = (usize, usize, u64, bool, bool, bool);

#[derive(Deserialize)]
struct Report {
    data: [Export; 1],
}

#[derive(Deserialize)]
struct Export {
    files: Vec<Source>,
}

#[derive(Deserialize)]
struct Source {
    filename: PathBuf,
    segments: Vec<Segment>,
}

#[derive(Debug, Default, PartialEq)]
struct Counts {
    covered: usize,
    total: usize,
}

impl Counts {
    fn passes(&self) -> bool {
        self.total > 0 && 100 * self.covered >= 85 * self.total
    }
}

struct Statements {
    // Each segment runs to the next start. A gap or a missing counter
    // terminates the previous segment without supplying a new count.
    starts: BTreeMap<usize, Option<u64>>,
    counts: Counts,
}

fn test_only(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("test")
            || (a.path().is_ident("cfg")
                && a.parse_args::<syn::Ident>().is_ok_and(|arg| arg == "test"))
    })
}

impl<'ast> Visit<'ast> for Statements {
    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        if !test_only(&module.attrs) {
            visit::visit_item_mod(self, module);
        }
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        if !test_only(&function.attrs) {
            visit::visit_item_fn(self, function);
        }
    }

    fn visit_block(&mut self, block: &'ast syn::Block) {
        for (i, stmt) in block.stmts.iter().enumerate() {
            let executable = match stmt {
                Stmt::Item(_) => false,
                Stmt::Local(local) => local.init.is_some(),
                Stmt::Expr(syn::Expr::Verbatim(tokens), _) if tokens.is_empty() => false,
                // A block's final value is an expression, not a statement.
                Stmt::Expr(_, None) => i + 1 != block.stmts.len(),
                _ => true,
            };
            if executable {
                let span = stmt.span().byte_range();
                // Use the first mapped region, never the maximum hit count
                // of a line or of a statement containing nested blocks.
                let at_start = self
                    .starts
                    .range(..=span.start)
                    .next_back()
                    .and_then(|(_, n)| *n);
                let hits = at_start.or_else(|| self.starts.range(span).find_map(|(_, n)| *n));
                self.counts.total += 1;
                self.counts.covered += usize::from(hits.is_some_and(|n| n > 0));
            }
            visit::visit_stmt(self, stmt);
        }
    }
}

fn measure(code: &str, segments: &[Segment]) -> Result<Counts, Box<dyn Error>> {
    let mut lines = vec![0];
    lines.extend(code.match_indices('\n').map(|(index, _)| index + 1));
    let mut starts = BTreeMap::new();
    for &(line, column, hits, counted, _, gap) in segments {
        if line == 0 || column == 0 || line > lines.len() {
            return Err("invalid LLVM source position".into());
        }
        let offset = lines[line - 1] + column - 1;
        if offset > *lines.get(line).unwrap_or(&code.len()) {
            return Err("LLVM column outside source".into());
        }
        starts.insert(offset, (counted && !gap).then_some(hits));
    }
    let mut visitor = Statements {
        starts,
        counts: Counts::default(),
    };
    let file = syn::parse_file(code)?;
    if !test_only(&file.attrs) {
        visitor.visit_file(&file);
    }
    Ok(visitor.counts)
}

fn scan(
    dir: &Path,
    files: &BTreeMap<PathBuf, Vec<Segment>>,
    counts: &mut Counts,
) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            scan(&path, files, counts)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let segments = files.get(&path).map_or(&[][..], Vec::as_slice);
            let result = measure(&fs::read_to_string(&path)?, segments)?;
            if result.total > 0 {
                println!("{}/{} {}", result.covered, result.total, path.display());
            }
            counts.total += result.total;
            counts.covered += result.covered;
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected llvm-cov JSON")?;
    let report: Report = serde_json::from_slice(&fs::read(path)?)?;
    let [export] = report.data;
    let mut files = BTreeMap::new();
    for source in export.files {
        if files
            .insert(source.filename.canonicalize()?, source.segments)
            .is_some()
        {
            return Err("duplicate coverage file".into());
        }
    }

    // Walk the source tree separately. Even an entirely unreported file
    // contributes its executable statements to the denominator.
    let metadata = Command::new("cargo")
        .args(["metadata", "--locked", "--format-version", "1", "--no-deps"])
        .output()?;
    if !metadata.status.success() {
        return Err("could not enumerate workspace packages".into());
    }
    let workspace: serde_json::Value = serde_json::from_slice(&metadata.stdout)?;
    let root = Path::new(workspace["workspace_root"].as_str().ok_or("no workspace")?);
    let mut counts = Counts::default();
    for pkg in workspace["packages"].as_array().ok_or("no packages")? {
        let package = Path::new(pkg["manifest_path"].as_str().ok_or("no manifest")?)
            .parent()
            .ok_or("no package")?;
        if package != root.join(".ckeletin/conform") {
            scan(&package.join("src").canonicalize()?, &files, &mut counts)?;
        }
    }
    println!(
        "Statement coverage: {}/{} (minimum 85%)",
        counts.covered, counts.total
    );
    if !counts.passes() {
        return Err("statement coverage below 85% or empty".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_statement_floor() {
        for hits in [849, 850] {
            let code = format!(
                "fn run() {{ {}{} }}",
                "hit();".repeat(hits),
                "miss();".repeat(1000 - hits)
            );
            let segments = vec![
                (1, 12, 1, true, true, false),
                (1, 12 + 6 * hits, 0, true, true, false),
            ];
            let result = measure(&code, &segments).unwrap();
            assert_eq!(
                result,
                Counts {
                    covered: hits,
                    total: 1000
                }
            );
            assert_eq!(result.passes(), hits == 850);
        }
        assert!(!Counts::default().passes());
    }

    #[test]
    fn separate_columns_nested_blocks_and_test_code() {
        let code = r#"
fn run() {
    let π = 1; skip();
    if enabled() { missed(); }
    done()
}
#[cfg(test)] mod tests { fn helper() { hit(); } }
#[test] fn runs() { run(); }
"#;
        let segments = vec![
            (3, 14, 1, true, true, false),
            (3, 17, 0, true, true, false),
            (3, 23, 0, false, false, false),
            (4, 8, 1, true, true, false),
            (4, 20, 0, true, true, false),
        ];
        assert_eq!(
            measure(code, &segments).unwrap(),
            Counts {
                covered: 2,
                total: 4
            }
        );
    }

    #[test]
    fn missing_counts_and_gap_regions_do_not_earn_hits() {
        let code = "fn run() { call(); }";
        for segments in [
            vec![],
            vec![(1, 12, 1, true, true, true)],
            vec![(1, 12, 1, false, true, false)],
        ] {
            assert_eq!(
                measure(code, &segments).unwrap(),
                Counts {
                    covered: 0,
                    total: 1
                }
            );
        }
    }
}
