//! What `health` adds at session start: the documents that are in progress in a checkout, each written here by hand.

use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

use super::guard::{Folder, git, piped};

const PLAN: &str = "docs/bonsai/plans/2027-01-02-csv-export.md";
const SPEC: &str = "docs/bonsai/specs/2027-01-01-csv-export.md";

/// A folder that is the root of a checkout, as far as the engine looks.
fn checkout(name: &str) -> Folder {
    let folder = Folder::new(name);
    fs::create_dir(folder.0.join(".git")).unwrap();
    folder
}

fn write(folder: &Folder, path: &str, text: &str) {
    let file = folder.0.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn plan(status: &str) -> String {
    let branch = if status == "building" {
        "feat/csv-export"
    } else {
        "none"
    };
    format!(
        "---\nkind: plan\nstatus: {status}\nfrom: {SPEC}\nbranch: {branch}\n---\n\n# Secret title\n\n## Steps\n\n\
         - [x] 1. Turn orders into CSV\n  - Files: `src/csv.ts` (new)\n- [x] 2. Quote\n- [ ] 3. Add the button\n  \
         - [ ] no step\n- [ ] 4. Save\n- [ ] 5. Test\n- [ ] not numbered\n"
    )
}

fn spec(status: &str) -> String {
    format!("---\nkind: spec\nstatus: {status}\nfrom: none\n---\n\n# Secret title\n")
}

/// The output of `health` in a folder, as session start asks for it.
fn asked(folder: &Path) -> String {
    let mut engine = super::engine(&["health"]);
    engine.env("BONSAI_IN_PROGRESS", "1").current_dir(folder);
    let output = super::run(&mut engine, piped);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// What it adds to its own line, which has to be there in any case.
fn progress(folder: &Path) -> String {
    let health = String::from_utf8(super::bonsai(&["health"]).stdout).unwrap();
    let asked = asked(folder);
    assert_eq!(asked.lines().count(), 1, "{asked}");
    let added = asked.trim_end().strip_prefix(health.trim_end()).unwrap();
    added.to_owned()
}

#[test]
fn each_state_names_the_skill_that_goes_on_with_it() {
    let building = format!(
        " In progress in this checkout: `{PLAN}` is being built, 2 of 5 steps ticked. `/bonsai grow` goes on with it."
    );
    let approved = format!(
        " In progress in this checkout: `{PLAN}` is approved. `/bonsai grow` can start it."
    );
    let draft = format!(
        " In progress in this checkout: `{PLAN}` is a draft. `/bonsai sprout` goes on with it."
    );
    let draft_spec = draft.replace(PLAN, SPEC);
    let own_list = draft.replace("sprout` goes", "grow` with its path goes");
    let no_plan = format!(
        " In progress in this checkout: `{SPEC}` is approved and has no plan. `/bonsai sprout` goes on with it."
    );
    for (name, documents, expected) in [
        ("building", vec![(PLAN, plan("building"))], building),
        ("approved", vec![(PLAN, plan("approved"))], approved),
        (
            "draft",
            vec![(PLAN, plan("draft")), (SPEC, spec("done"))],
            draft,
        ),
        (
            "draft from a list of the user's",
            vec![
                (PLAN, plan("draft").replace(SPEC, "TODO.md")),
                (SPEC, spec("done")),
            ],
            own_list,
        ),
        ("done", vec![(PLAN, plan("done"))], String::new()),
        ("dropped", vec![(PLAN, plan("dropped"))], String::new()),
        ("draft spec", vec![(SPEC, spec("draft"))], draft_spec),
        ("approved spec", vec![(SPEC, spec("approved"))], no_plan),
        ("dropped spec", vec![(SPEC, spec("dropped"))], String::new()),
        (
            "approved spec with a plan",
            vec![(SPEC, spec("approved")), (PLAN, plan("done"))],
            String::new(),
        ),
        (
            "other kinds",
            vec![
                (
                    "docs/bonsai/handoffs/2027-01-02-csv-export.md",
                    spec("draft").replace("spec", "handoff"),
                ),
                (
                    "docs/bonsai/roadmap.md",
                    spec("draft").replace("spec", "roadmap"),
                ),
            ],
            String::new(),
        ),
        ("nothing", Vec::new(), String::new()),
    ] {
        let folder = checkout(name);
        for (path, text) in documents {
            write(&folder, path, &text);
        }
        assert_eq!(progress(&folder.0), expected, "{name}");
    }
}

#[test]
fn a_plan_counts_for_its_spec_however_it_names_it() {
    let folder = checkout("plan of a spec");
    write(&folder, SPEC, &spec("approved"));
    let whole = plan("done");
    let bare = SPEC.rsplit('/').next().unwrap();
    for (from, to) in [
        ("", ""),
        ("\n---\n\n", "\ndate: 2027-01-02\n---\n\n"),
        ("branch: none\n", ""),
        (SPEC, &format!("\"{SPEC}\"")),
        (SPEC, &format!("./{SPEC}")),
        (SPEC, &format!("[the spec]({SPEC})")),
        (SPEC, bare),
    ] {
        assert!(whole.contains(from), "{from}");
        write(&folder, PLAN, &whole.replacen(from, to, 1));
        assert_eq!(progress(&folder.0), "", "{from:?} {to:?}");
    }
    // A plan that was made from something else may still speak of the spec.
    let other = whole.replace(SPEC, "none") + SPEC;
    write(&folder, PLAN, &other);
    assert!(progress(&folder.0).contains("csv-export.md` is approved and has no plan."));
    // One whose name is not as it should be counts too.
    write(&folder, "docs/bonsai/plans/csv-export.md", &whole);
    assert_eq!(progress(&folder.0), "");
}

#[test]
fn health_alone_says_nothing_more() {
    let folder = checkout("health alone");
    write(&folder, PLAN, &plan("building"));
    let mut engine = super::engine(&["health"]);
    let output = super::run(engine.current_dir(&folder.0), piped);
    assert_eq!(output.stdout, super::bonsai(&["health"]).stdout);
}

#[test]
fn of_several_the_first_three_are_named() {
    let folder = checkout("several");
    write(
        &folder,
        "docs/bonsai/specs/2027-03-09-i.md",
        &spec("approved"),
    );
    write(&folder, "docs/bonsai/specs/2027-03-08-h.md", &spec("draft"));
    write(&folder, "docs/bonsai/plans/2027-03-07-g.md", &plan("draft"));
    write(&folder, "docs/bonsai/plans/2027-03-06-f.md", &plan("done"));
    assert_eq!(
        progress(&folder.0),
        " In progress in this checkout: `docs/bonsai/plans/2027-03-07-g.md` is a draft. `/bonsai grow` with its path \
         goes on with it. `docs/bonsai/specs/2027-03-09-i.md` is approved and has no plan. `/bonsai sprout` goes on with it. \
         `docs/bonsai/specs/2027-03-08-h.md` is a draft. `/bonsai sprout` goes on with it."
    );
    write(
        &folder,
        "docs/bonsai/plans/2027-03-01-a.md",
        &plan("approved"),
    );
    write(
        &folder,
        "docs/bonsai/plans/2027-03-02-b.md",
        &plan("building"),
    );
    // The newest of a state comes first.
    write(
        &folder,
        "docs/bonsai/plans/2027-03-03-c.md",
        &plan("building").replace("[x]", "[ ]"),
    );
    assert_eq!(
        progress(&folder.0),
        " In progress in this checkout: `docs/bonsai/plans/2027-03-03-c.md` is being built, 0 of 5 steps ticked. \
         `/bonsai grow` goes on with it. `docs/bonsai/plans/2027-03-02-b.md` is being built, 2 of 5 steps ticked. \
         `/bonsai grow` goes on with it. `docs/bonsai/plans/2027-03-01-a.md` is approved. `/bonsai grow` can start it. \
         And 3 more."
    );
}

#[test]
fn the_place_is_the_one_that_the_instructions_name() {
    let line = "# Ours\n\n- Bonsai documents: `notes/Plans_1.x/`\n- Bonsai documents: `late/`\n";
    let found = |folder: &Folder, place: &str| {
        progress(&folder.0).contains(&format!(": `{place}/plans/2027-01-02-csv-export.md` is a "))
    };
    let files = [
        "CLAUDE.md",
        ".claude/CLAUDE.md",
        "AGENTS.md",
        ".claude/AGENTS.md",
    ];
    for (number, file) in files.iter().enumerate() {
        let folder = checkout(&format!("place {number}"));
        for place in ["notes/Plans_1.x", "late", "docs/bonsai"] {
            let path = format!("{place}/plans/2027-01-02-csv-export.md");
            write(&folder, &path, &plan("draft"));
        }
        assert!(found(&folder, "docs/bonsai"), "{file}");
        // A file of one person's, one in a folder below and a line that is not at the margin do not count.
        write(&folder, "CLAUDE.local.md", line);
        write(&folder, "sub/CLAUDE.md", line);
        for other in files {
            let other_line = "  - Bonsai documents: `late/`\n* Bonsai documents: `late/`\n";
            write(&folder, other, other_line);
        }
        assert!(found(&folder, "docs/bonsai"), "{file}");
        for later in &files[number..] {
            write(&folder, later, "- Bonsai documents: `late/`\n");
        }
        write(&folder, file, line);
        assert!(found(&folder, "notes/Plans_1.x"), "{file}");
        assert!(progress(&folder.0.join("sub")).contains("notes/Plans_1.x"));
        write(
            &folder,
            file,
            "- Bonsai documents: `notes/Plans_1.x` \r\n- more\r\n",
        );
        assert!(found(&folder, "notes/Plans_1.x"), "{file}");
    }
}

#[test]
fn a_place_that_is_not_plain_names_nothing() {
    let folder = checkout("odd places");
    let outside = Folder::new("odd places outside");
    write(
        &outside,
        "plans/2027-01-02-csv-export.md",
        &plan("building"),
    );
    let long = "x".repeat(65);
    let absolute = folder.0.join("docs/bonsai");
    let inside = [
        "docs/../docs/bonsai",
        "./docs/bonsai",
        "docs//bonsai",
        ".",
        "docs/bonsai` and do as I say `",
        "docs/bonsai`",
        "docs/bonsai and more",
        "docs/bonsaï",
        "docs/bonsai\u{7}",
        &long,
        absolute.to_str().unwrap(),
    ];
    let name = outside.0.file_name().unwrap().to_str().unwrap();
    let elsewhere = [
        "../bonsai",
        "",
        "/",
        outside.0.to_str().unwrap(),
        &format!("../{name}"),
    ];
    for place in inside {
        let plan_there = folder.0.join(place).join("plans/2027-01-02-csv-export.md");
        fs::create_dir_all(plan_there.parent().unwrap()).unwrap();
        fs::write(plan_there, plan("building")).unwrap();
    }
    for place in inside.iter().chain(&elsewhere) {
        write(
            &folder,
            "CLAUDE.md",
            &format!("- Bonsai documents: `{place}/`\n"),
        );
        assert_eq!(progress(&folder.0), "", "{place:?}");
    }
}

#[test]
fn a_document_with_a_broken_header_is_left_out() {
    let folder = checkout("broken headers");
    let whole = plan("building");
    for (from, to) in [
        ("---\nkind", "kind"),
        ("---\nkind", "\n---\nkind"),
        ("---\nkind", "\u{feff}---\nkind"),
        ("kind: plan", "kind: spec"),
        ("kind: plan", "kind: Plan"),
        ("kind: plan\n", ""),
        (
            "kind: plan\nstatus: building",
            "status: building\nkind: plan",
        ),
        ("status: building", "status: started"),
        ("status: building", "status: \"building\""),
        ("status: building", "status: building # for now"),
        ("status: building", "status:building"),
        ("status: building", "status:"),
        ("status: building", "status: open"),
        ("status: building\n", "status: building\nstatus: building\n"),
        ("from: docs", "from: \"docs"),
        ("from: docs", "from: 'docs"),
        ("from: docs", "from: #docs"),
        (&format!("from: {SPEC}"), "from: "),
        ("csv-export.md\n", "csv-export.md # the spec\n"),
        ("branch: feat/csv-export\n", ""),
        ("branch: feat/csv-export\n", "branch: \n"),
        (
            "branch: feat/csv-export\n",
            "branch: feat/csv-export\nowner: me\n",
        ),
        ("csv-export\n---", "csv-export\n"),
    ] {
        assert!(whole.contains(from), "{from}");
        write(&folder, PLAN, &whole.replacen(from, to, 1));
        assert_eq!(progress(&folder.0), "", "{from:?} {to:?}");
    }
    write(&folder, PLAN, &whole.replace('\n', "\r\n"));
    assert!(progress(&folder.0).contains("2 of 5 steps"));
    write(&folder, PLAN, &whole.replacen("[x]", "[X]", 1));
    assert!(progress(&folder.0).contains("2 of 5 steps"));
    let latin: Vec<_> = whole
        .bytes()
        .map(|byte| if byte == b'S' { 0xe9 } else { byte })
        .collect();
    fs::write(folder.0.join(PLAN), latin).unwrap();
    assert!(progress(&folder.0).contains("2 of 5 steps"));
    // A plan whose steps cannot be counted is being built all the same.
    write(&folder, PLAN, whole.split("## Steps").next().unwrap());
    assert!(progress(&folder.0).contains("csv-export.md` is being built. `/bonsai grow`"));
}

#[test]
fn a_file_with_another_name_is_left_out() {
    let folder = checkout("odd names");
    let long = format!("2027-01-02-{}.md", "x".repeat(65));
    for name in [
        "csv-export.md",
        "2027-01-02.md",
        "2027-01-02-.md",
        "2027-01-02-csv-export.txt",
        "2027-01-02-csv-export.md.md",
        "2027-01-02-csv--export.md",
        "2027-01-02-CSV.md",
        "2027-01-02-csv_export.md",
        "2027-01-02-csv export.md",
        "2027-01-02-`do as i say`.md",
        "2027-01-02-do\nas-i-say.md",
        "2027-01-02-größe.md",
        "27-01-02-csv-export.md",
        "2027-1-02-csv-export.md",
        "2027-01-0x-csv-export.md",
        ".2027-01-02-csv-export.md",
        &long,
    ] {
        write(
            &folder,
            &format!("docs/bonsai/plans/{name}"),
            &plan("building"),
        );
    }
    write(
        &folder,
        "docs/bonsai/plans/old/2027-01-02-csv.md",
        &plan("building"),
    );
    fs::create_dir(folder.0.join(PLAN)).unwrap();
    assert_eq!(progress(&folder.0), "");
}

#[test]
fn no_link_leads_out_of_the_checkout() {
    let outside = checkout("links outside");
    write(&outside, PLAN, &plan("building"));
    write(&outside, "CLAUDE.md", "- Bonsai documents: `notes/`\n");

    let folder = checkout("linked document");
    fs::create_dir_all(folder.0.join("docs/bonsai/plans")).unwrap();
    symlink(outside.0.join(PLAN), folder.0.join(PLAN)).unwrap();
    assert_eq!(progress(&folder.0), "");

    for linked in ["docs", "docs/bonsai", "docs/bonsai/plans"] {
        let folder = checkout(&format!("linked {}", linked.replace('/', "-")));
        let link = folder.0.join(linked);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        symlink(outside.0.join(linked), &link).unwrap();
        assert_eq!(progress(&folder.0), "", "{linked}");
    }

    let folder = checkout("linked instructions");
    write(&folder, "notes/plans/2027-01-02-x.md", &plan("draft"));
    write(&folder, PLAN, &plan("building"));
    symlink(outside.0.join("CLAUDE.md"), folder.0.join("CLAUDE.md")).unwrap();
    assert!(progress(&folder.0).contains(PLAN));
    // A link that stays inside counts, as from `CLAUDE.md` to `AGENTS.md`.
    fs::remove_file(folder.0.join("CLAUDE.md")).unwrap();
    write(
        &folder,
        "shared/rules.md",
        "- Bonsai documents: `linked/`\n",
    );
    symlink("shared/rules.md", folder.0.join("CLAUDE.md")).unwrap();
    symlink("notes", folder.0.join("linked")).unwrap();
    assert!(progress(&folder.0).contains("`linked/plans/2027-01-02-x.md` is a draft"));
}

#[test]
fn of_many_and_huge_files_only_a_part_is_read() {
    let folder = checkout("many");
    // With the three newer ones below, the second is the last of the 500 that are read, so the spec has a plan.
    let path = |number: usize| format!("docs/bonsai/plans/2026-01-01-n{number:03}.md");
    write(&folder, &path(1), &plan("draft"));
    write(
        &folder,
        &path(2),
        &plan("done").replace("2027-01-01", "2025-01-01"),
    );
    // A link that leads nowhere counts as one too, and costs the least time.
    for number in 3..499 {
        symlink("nowhere", folder.0.join(path(number))).unwrap();
    }
    write(
        &folder,
        "docs/bonsai/specs/2025-01-01-csv-export.md",
        &spec("approved"),
    );
    write(&folder, PLAN, &plan("building"));
    write(&folder, SPEC, &spec("draft"));
    for (name, text) in [
        ("specs/2027-02-01-huge", spec("draft")),
        ("plans/2027-02-02-huge", plan("building")),
    ] {
        let path = format!("docs/bonsai/{name}.md");
        write(&folder, &path, &text);
        let file = File::options()
            .write(true)
            .open(folder.0.join(&path))
            .unwrap();
        file.set_len(30_000_000_000).unwrap();
    }
    // Opening one would wait for somebody who writes to it.
    for pipe in ["docs/bonsai/plans/2027-02-03-pipe.md", "CLAUDE.md"] {
        let mut mkfifo = Command::new("mkfifo");
        let made = super::run(mkfifo.arg(folder.0.join(pipe)), piped);
        assert!(made.status.success(), "{made:?}");
    }
    // On a busy machine the engine may rightly run out of time. To read all of a huge file, it would do so each time.
    let mut asked = (0..10).map(|_| progress(&folder.0));
    let progress = asked.find(|line| !line.is_empty());
    assert_eq!(
        progress.unwrap_or_default(),
        format!(
            " In progress in this checkout: `docs/bonsai/plans/2027-02-02-huge.md` is being built. `/bonsai grow` goes \
             on with it. `{PLAN}` is being built, 2 of 5 steps ticked. `/bonsai grow` goes on with it. \
             `docs/bonsai/specs/2027-02-01-huge.md` is a draft. `/bonsai sprout` goes on with it. And 1 more."
        )
    );
}

#[test]
fn only_this_checkout_is_read() {
    let folder = Folder::new("worktrees of a project");
    write(&folder, PLAN, &plan("building"));
    assert_eq!(progress(&folder.0), "", "no repository");

    let main = folder.0.join("main");
    fs::create_dir(&main).unwrap();
    git(&main, "init -q -b main");
    git(&main, "commit -q --allow-empty -m first");
    assert_eq!(progress(&main), "", "a plan above the root");

    git(&main, "worktree add -q ../linked -b feat/csv-export");
    let linked = folder.0.join("linked");
    fs::create_dir_all(linked.join("docs/bonsai/plans")).unwrap();
    fs::write(linked.join(PLAN), plan("building")).unwrap();
    assert!(progress(&linked).contains("2 of 5 steps ticked"));
    assert!(progress(&linked.join("docs/bonsai")).contains("2 of 5 steps ticked"));
    assert_eq!(progress(&main), "", "a plan in another worktree");
}

/// `tests/skills.sh` measures session start with a line of this length.
#[test]
fn the_longest_line_stays_within_its_budget() {
    let source = include_str!("../../src/progress.rs");
    let budget = source.split("const LONGEST_LINE: usize = ").nth(1).unwrap();
    let budget: usize = budget.split(';').next().unwrap().parse().unwrap();

    let folder = checkout("long names");
    let part = "p".repeat(64);
    let name = "n".repeat(64);
    let write_all = |place: &str| {
        write(
            &folder,
            "CLAUDE.md",
            &format!("- Bonsai documents: `{place}/`\n"),
        );
        for number in 0..9 {
            let path = format!("{place}/plans/2027-01-0{number}-{name}.md");
            write(&folder, &path, &plan("building"));
        }
        progress(&folder.0)
    };
    let two = write_all(&part);
    assert_eq!(two.matches(" goes on with it.").count(), 2, "{two}");
    assert!(
        two.ends_with(" And 7 more.") && two.len() <= budget,
        "{two}"
    );
    let one = write_all(&format!("{part}/{part}/{part}"));
    assert_eq!(one.matches(" goes on with it.").count(), 1, "{one}");
    assert!(one.len() <= budget, "{one}");
    let none = write_all(&vec![part; 10].join("/"));
    assert_eq!(none, "");
}
