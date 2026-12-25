// Parsed as source only. No framework build or database required.
#[derive(serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum State {
    InProgress,
    #[serde(rename = "done")]
    Finished,
}

#[laravel::model]
#[serde(rename_all = "camelCase")]
struct Project {
    id: laravel::str::Ulid,
    display_name: Option<String>,
    state: State,
    #[serde(skip_serializing)]
    secret: PasswordHash,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
    #[has_many]
    tasks: HasMany<Task>,
}

#[model]
struct Task {
    id: u64,
    #[belongs_to]
    project: BelongsTo<Option<Project>>,
}

#[derive(Serialize)]
struct Report {
    projects: Paginator<Project>,
    #[serde(rename(serialize = "time-series", deserialize = "other"))]
    series: BTreeMap<String, Vec<Option<Decimal>>>,
}

#[derive(Serialize)]
struct Unrelated {
    internal: Unsupported,
}
