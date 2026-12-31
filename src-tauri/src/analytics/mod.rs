pub mod dto;
pub mod snapshot_diff;
pub mod squad_overview;
pub mod stats;
pub mod uma_deep_dive;

use crate::catalog::CatalogStore;
use crate::db::Database;
use crate::error::AppResult;
use crate::paths::AppPaths;

use self::dto::{
    AppDataStatusDto, PlaybookStyleFilter, SampleWindow, SnapshotDiffDto, SquadOverviewDto,
    UmaDeepDiveDto,
};
use self::snapshot_diff::compute_snapshot_diff;
use self::squad_overview::{latest_score_reference, query_squad_overview};
use self::uma_deep_dive::query_uma_deep_dive;

pub fn get_squad_overview(
    db: &Database,
    catalog: &CatalogStore,
    window: SampleWindow,
) -> AppResult<SquadOverviewDto> {
    query_squad_overview(db, catalog, window)
}

pub fn get_uma_deep_dive(
    db: &Database,
    catalog: &CatalogStore,
    trained_chara_id: i64,
    distance_type: u8,
    playbook_filter: PlaybookStyleFilter,
) -> AppResult<UmaDeepDiveDto> {
    query_uma_deep_dive(
        db,
        catalog,
        trained_chara_id,
        distance_type,
        playbook_filter,
    )
}

pub fn compare_snapshots(
    db: &Database,
    catalog: &CatalogStore,
    current_id: i64,
    compare_id: i64,
    distance_type: u8,
) -> AppResult<SnapshotDiffDto> {
    let conn = db.conn()?;
    let (opp_rate, latest_bonus) = latest_score_reference(&conn)?;
    compute_snapshot_diff(
        &conn,
        catalog,
        current_id,
        compare_id,
        distance_type,
        opp_rate,
        latest_bonus,
    )
}

pub fn get_app_data_status(
    db: &Database,
    catalog: &CatalogStore,
    paths: &AppPaths,
) -> AppResult<AppDataStatusDto> {
    let conn = db.conn()?;
    let total_matches: u32 = conn.query_row("SELECT COUNT(*) FROM matches", [], |r| r.get(0))?;
    let total_snapshots: u32 =
        conn.query_row("SELECT COUNT(*) FROM trained_uma_snapshots", [], |r| {
            r.get(0)
        })?;
    let guard = catalog.read()?;

    Ok(AppDataStatusDto {
        total_matches,
        total_snapshots,
        captures_dir: paths.captures_dir.display().to_string(),
        db_path: paths.db_path.display().to_string(),
        catalog_generated_at: guard.catalog.generated_at.clone(),
        skills_count: guard.catalog.skills.len() as u32,
    })
}
