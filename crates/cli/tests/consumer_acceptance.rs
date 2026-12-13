//! Only the reference implementation must qualify its PR checkout.
use std::fs;
use std::path::Path;

#[test]
fn consumer_job_tests_the_pr_commit_with_a_pinned_runner() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    if !manifest.contains(concat!("peiman/ckeletin-", "rust")) {
        return;
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/ci.yml")).unwrap();
    let (_, after) = workflow
        .split_once("\n  consumer:\n")
        .expect("consumer job");
    let job = after
        .lines()
        .take_while(|line| line.starts_with("    ") || line.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(job.contains("github.event_name == 'pull_request'"));
    assert!(job.contains("needs: native"));
    assert!(job.contains("needs.native.result != 'success'"));
    let native = workflow
        .split_once("\n  native:\n")
        .expect("native demo job")
        .1
        .split_once("\n  consumer:\n")
        .unwrap()
        .0;
    assert!(native.contains("windows-latest") && native.contains("macos-latest"));
    assert!(native.contains("suite: native"));
    // Git Bash remaps /tmp after TMP and TEMP change. Start with a native
    // path so later steps never resolve the same folder twice.
    assert!(native.contains("runner.temp"));
    assert!(!native.contains("cygpath"));
    assert!(native.contains("ref: ${{ github.event.pull_request.head.sha }}"));
    assert!(job.contains("ref: ${{ github.event.pull_request.head.sha }}"));
    assert!(job.contains("persist-credentials: false"));
    let revision = job
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("- uses: peiman/ckeletin/.github/actions/consumer@")
        })
        .expect("shared runner");
    assert!(native.contains(&format!("actions/consumer@{revision}")));
    assert_eq!(revision.len(), 40);
    assert!(revision.bytes().all(|byte| byte.is_ascii_hexdigit()));
}
