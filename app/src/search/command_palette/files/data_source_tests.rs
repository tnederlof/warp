use std::collections::HashSet;

use repo_metadata::repositories::DetectedRepositories;
use repo_metadata::RepoMetadataModel;
use warpui::App;

use super::{FileDataSource, FileDataSourceMode};
use crate::search::command_palette::mixer::CommandPaletteItemAction;
use crate::search::data_source::{Query, QueryFilter};
use crate::search::files::model::FileSearchModel;
use crate::search::files::search_item::FileSearchResult;
use crate::search::mixer::AsyncDataSource;
use crate::workspace::ActiveSession;

fn make_file(path: &str) -> FileSearchResult {
    FileSearchResult {
        path: path.to_string(),
        project_directory: "/project".to_string(),
        is_directory: false,
    }
}

fn make_dir(path: &str) -> FileSearchResult {
    FileSearchResult {
        path: path.to_string(),
        project_directory: "/project".to_string(),
        is_directory: true,
    }
}

/// Build a `FileDataSource` backed by an explicit set of contents so the test can
/// mix files and directories without relying on filesystem scanning.
fn data_source_with_contents(contents: Vec<FileSearchResult>) -> FileDataSource {
    FileDataSource {
        mode: FileDataSourceMode::CurrentFolder {
            cached_contents: contents,
        },
    }
}

/// Collect the file paths surfaced by `accept_result`, split into files and directories.
fn opened_paths(
    results: &[crate::search::data_source::QueryResult<CommandPaletteItemAction>],
) -> (Vec<String>, Vec<String>) {
    let mut files = Vec::new();
    let mut directories = Vec::new();
    for result in results {
        match result.accept_result() {
            CommandPaletteItemAction::OpenFile { path, .. } => files.push(path),
            CommandPaletteItemAction::OpenDirectory { path, .. } => directories.push(path),
            _ => {}
        }
    }
    (files, directories)
}

/// The `files:` surface must return files only for BOTH the empty (zero-state) query
/// and a fuzzy query, even when a directory matches. Directories must never consume a
/// result slot or appear in the results.
#[test]
fn test_files_data_source_excludes_directories_for_empty_and_fuzzy_queries() {
    App::test((), |app| async move {
        app.add_singleton_model(|_| DetectedRepositories::default());
        app.add_singleton_model(RepoMetadataModel::new);
        app.add_singleton_model(FileSearchModel::new);
        app.add_singleton_model(|_| ActiveSession::default());
        app.add_singleton_model(|_| crate::code::opened_files::OpenedFilesModel::new());

        // A directory that matches the same fuzzy query as the file, plus the file itself.
        let contents = vec![
            make_dir("src/components"),
            make_file("src/components/button.rs"),
        ];
        let data_source = data_source_with_contents(contents);

        // Zero-state (empty query): the directory must be absent, the file present.
        let zero_state_results = app
            .read(|ctx| {
                data_source.run_query(
                    &Query {
                        text: String::new(),
                        filters: HashSet::from([QueryFilter::Files]),
                    },
                    ctx,
                )
            })
            .await
            .expect("zero-state query run failed");

        let (files, directories) = opened_paths(&zero_state_results);
        assert!(
            directories.is_empty(),
            "expected no directories in zero-state results, got: {directories:?}"
        );
        assert_eq!(
            files,
            vec!["src/components/button.rs".to_string()],
            "expected only the file in zero-state results"
        );

        // Fuzzy query that matches BOTH the file and the directory: still files only.
        let fuzzy_results = app
            .read(|ctx| {
                data_source.run_query(
                    &Query {
                        text: "components".to_string(),
                        filters: HashSet::from([QueryFilter::Files]),
                    },
                    ctx,
                )
            })
            .await
            .expect("fuzzy query run failed");

        let (files, directories) = opened_paths(&fuzzy_results);
        assert!(
            directories.is_empty(),
            "expected no directories in fuzzy results, got: {directories:?}"
        );
        assert!(
            files.contains(&"src/components/button.rs".to_string()),
            "expected the file to remain available in fuzzy results, got: {files:?}"
        );
    });
}
