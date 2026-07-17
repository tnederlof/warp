use std::collections::HashSet;

use repo_metadata::repositories::DetectedRepositories;
use repo_metadata::RepoMetadataModel;
use warpui::App;

use super::{FileDataSource, FileDataSourceMode};
use crate::code::opened_files::OpenedFilesModel;
use crate::search::data_source::{Query, QueryFilter};
use crate::search::files::model::FileSearchModel;
use crate::search::files::search_item::FileSearchResult;
use crate::search::mixer::AsyncDataSource;

#[test]
fn excludes_directories_from_empty_and_fuzzy_queries() {
    App::test((), |app| async move {
        app.add_singleton_model(|_| DetectedRepositories::default());
        app.add_singleton_model(RepoMetadataModel::new);
        app.add_singleton_model(FileSearchModel::new);
        app.add_singleton_model(|_| OpenedFilesModel::new());

        let data_source = FileDataSource {
            mode: FileDataSourceMode::CurrentFolder {
                cached_contents: vec![
                    FileSearchResult {
                        path: "src/shared.rs".to_string(),
                        project_directory: "/project".to_string(),
                        is_directory: false,
                    },
                    FileSearchResult {
                        path: "src/shared/".to_string(),
                        project_directory: "/project".to_string(),
                        is_directory: true,
                    },
                ],
            },
        };

        for query_text in ["", "shared"] {
            let query = Query {
                filters: HashSet::from([QueryFilter::Files]),
                text: query_text.to_string(),
            };
            let results = app
                .read(|app| data_source.run_query(&query, app))
                .await
                .unwrap();
            let labels: Vec<_> = results
                .iter()
                .map(|result| result.accessibility_label())
                .collect();

            assert_eq!(labels, ["File: src/shared.rs"]);
        }
    })
}
