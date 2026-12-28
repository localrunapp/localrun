use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::{named_params, params, Connection, Result};
use serde::{Deserialize, Serialize};

use crate::files::{create_private, data_file};
use crate::lock;
use crate::traffic::{Count, Kind, Minute, Traffic};

const HOUR: u64 = 60;
const DAY: u64 = 24 * HOUR;
const DAYS_KEPT: u64 = 31;
const TOP_SHOWN: usize = 6;
/// Old hours keep only this many paths, because scans ask for thousands.
const PATHS_KEPT: usize = 100;

const BUSY_TIMEOUT: Duration = Duration::from_secs(2);
const OPEN_ATTEMPTS: u32 = 10;
const RETRY_AFTER: Duration = Duration::from_millis(50);

const SCHEMA: &str = "
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
CREATE TABLE IF NOT EXISTS traffic (
    app TEXT, port INTEGER, minute INTEGER,
    requests INTEGER, errors INTEGER, received INTEGER, sent INTEGER, milliseconds INTEGER,
    PRIMARY KEY (minute, app, port)
) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS counts (
    app TEXT, port INTEGER, minute INTEGER, kind TEXT, name TEXT, requests INTEGER,
    PRIMARY KEY (minute, app, port, kind, name)
) WITHOUT ROWID;
";

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Period {
    Hour,
    #[default]
    Day,
    Week,
    Month,
}

impl Period {
    /// How many bars its chart has, and the minutes of each one.
    fn bars(self) -> (u64, u64) {
        match self {
            Self::Hour => (60, 1),
            Self::Day => (24, HOUR),
            Self::Week => (28, 6 * HOUR),
            Self::Month => (30, DAY),
        }
    }

    /// The first minute that it includes. `offset` is the time zone, because days end at midnight here. Old minutes are joined in
    /// hours, so only the last hour can start at any minute.
    fn start(self, now: u64, offset: i64) -> u64 {
        let (bars, minutes) = self.bars();
        let whole = match self {
            Self::Hour => return (now + 1).saturating_sub(bars * minutes),
            Self::Day => HOUR,
            Self::Week | Self::Month => DAY,
        } as i64;
        let here = now as i64 + offset;
        let end = (here.div_euclid(whole) + 1) * whole - offset;
        let start = (end.max(0) as u64).saturating_sub(bars * minutes);
        start - start % HOUR
    }
}

/// What an app received.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AppTraffic {
    pub app: String,
    pub port: u16,
    pub requests: u64,
    pub visitors: u64,
    pub errors: u64,
    pub bytes_received: u64,
    pub bytes_sent: u64,
}

/// The traffic of every app.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Summary {
    #[serde(flatten)]
    pub traffic: Traffic,
    /// The busiest first.
    pub apps: Vec<AppTraffic>,
}

/// Remembers the traffic of the last month in a file of this machine.
pub(crate) struct Store {
    connection: Mutex<Connection>,
}

impl Default for Store {
    /// Remembers nothing when LocalRun quits.
    fn default() -> Self {
        let connection = Connection::open_in_memory().expect("SQLite needs no file here");
        connection
            .execute_batch(SCHEMA)
            .expect("the schema is valid");
        Self {
            connection: Mutex::new(connection),
        }
    }
}

impl Store {
    pub fn load() -> Self {
        data_file("traffic.db")
            .and_then(Self::open)
            .unwrap_or_default()
    }

    fn open(path: PathBuf) -> Option<Self> {
        std::fs::create_dir_all(path.parent()?).ok()?;
        // Another LocalRun may be creating it now
        let _ = create_private(&path);
        for _ in 0..OPEN_ATTEMPTS {
            if let Ok(connection) = connect(&path) {
                return Some(Self {
                    connection: Mutex::new(connection),
                });
            }
            std::thread::sleep(RETRY_AFTER);
        }
        None
    }

    pub fn add(&self, app: &str, port: u16, minutes: &[(u64, Minute)]) -> Result<()> {
        let mut connection = lock(&self.connection);
        let change = connection.transaction()?;
        for (minute, totals) in minutes {
            change
                .prepare_cached(
                    "INSERT INTO traffic VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT DO UPDATE SET
                 requests = requests + excluded.requests, errors = errors + excluded.errors,
                 received = received + excluded.received, sent = sent + excluded.sent,
                 milliseconds = milliseconds + excluded.milliseconds",
                )?
                .execute(params![
                    app,
                    port,
                    *minute as i64,
                    totals.requests as i64,
                    totals.errors as i64,
                    totals.received as i64,
                    totals.sent as i64,
                    totals.milliseconds as i64
                ])?;
            for ((kind, name), requests) in &totals.counts {
                change
                    .prepare_cached(
                        "INSERT INTO counts VALUES (?, ?, ?, ?, ?, ?)
                     ON CONFLICT DO UPDATE SET requests = requests + excluded.requests",
                    )?
                    .execute(params![
                        app,
                        port,
                        *minute as i64,
                        kind.name(),
                        name,
                        *requests as i64
                    ])?;
            }
        }
        change.commit()
    }

    /// The traffic of an app, or of all of them.
    pub fn read(&self, period: Period, only: Option<(&str, u16)>, now: u64) -> Result<Traffic> {
        let connection = lock(&self.connection);
        let first = period.start(now, offset(&connection)?);
        let (bars, minutes) = period.bars();
        let (app, port) = only.unzip();
        let mut traffic = Traffic {
            series: vec![0; bars as usize],
            series_minutes: minutes,
            series_start: first * 60_000,
            ..Traffic::default()
        };
        let mut milliseconds = 0;
        let mut query = connection.prepare_cached(
            "SELECT minute, SUM(requests), SUM(errors), SUM(received), SUM(sent), SUM(milliseconds) FROM traffic
             WHERE minute >= :first AND (:app IS NULL OR app = :app AND port = :port) GROUP BY minute",
        )?;
        let mut rows =
            query.query(named_params! { ":first": first as i64, ":app": app, ":port": port })?;
        while let Some(row) = rows.next()? {
            let number = |index| row.get::<_, i64>(index).map(|value| value as u64);
            let requests = number(1)?;
            traffic.requests += requests;
            traffic.errors += number(2)?;
            traffic.bytes_received += number(3)?;
            traffic.bytes_sent += number(4)?;
            milliseconds += number(5)?;
            if let Some(bar) = traffic
                .series
                .get_mut(((number(0)? - first) / minutes) as usize)
            {
                *bar += requests;
            }
        }
        traffic.average_milliseconds = milliseconds.checked_div(traffic.requests).unwrap_or(0);

        let top = |kind: Kind| -> Result<Vec<Count>> {
            let mut query = connection.prepare_cached(
                "SELECT name, SUM(requests) AS total FROM counts
                 WHERE minute >= :first AND kind = :kind AND (:app IS NULL OR app = :app AND port = :port)
                 GROUP BY name ORDER BY total DESC, name LIMIT :limit",
            )?;
            let values = named_params! {
                ":first": first as i64, ":kind": kind.name(), ":app": app, ":port": port, ":limit": TOP_SHOWN as i64,
            };
            let rows = query.query_map(values, |row| {
                Ok(Count {
                    name: row.get(0)?,
                    requests: row.get::<_, i64>(1)? as u64,
                })
            })?;
            rows.collect()
        };
        traffic.paths = top(Kind::Path)?;
        traffic.countries = top(Kind::Country)?;
        traffic.devices = top(Kind::Device)?;
        traffic.statuses = top(Kind::Status)?;
        traffic.visitors = connection
            .prepare_cached(
                "SELECT COUNT(DISTINCT name) FROM counts
                 WHERE minute >= :first AND kind = :kind AND (:app IS NULL OR app = :app AND port = :port)",
            )?
            .query_row(
                named_params! { ":first": first as i64, ":kind": Kind::Visitor.name(), ":app": app, ":port": port },
                |row| row.get::<_, i64>(0),
            )? as u64;
        Ok(traffic)
    }

    pub fn summary(&self, period: Period, now: u64) -> Result<Summary> {
        let traffic = self.read(period, None, now)?;
        let connection = lock(&self.connection);
        let mut query = connection.prepare_cached(
            "SELECT app, port, SUM(requests) AS total, SUM(errors), SUM(received), SUM(sent),
                (SELECT COUNT(DISTINCT name) FROM counts
                 WHERE minute >= :first AND kind = :kind AND counts.app = traffic.app AND counts.port = traffic.port)
             FROM traffic WHERE minute >= :first GROUP BY app, port ORDER BY total DESC, app",
        )?;
        let values = named_params! { ":first": period.start(now, offset(&connection)?) as i64, ":kind": Kind::Visitor.name() };
        let rows = query.query_map(values, |row| {
            let number = |index| row.get::<_, i64>(index).map(|value| value as u64);
            Ok(AppTraffic {
                app: row.get(0)?,
                port: row.get(1)?,
                requests: number(2)?,
                errors: number(3)?,
                bytes_received: number(4)?,
                bytes_sent: number(5)?,
                visitors: number(6)?,
            })
        })?;
        Ok(Summary {
            traffic,
            apps: rows.collect::<Result<_>>()?,
        })
    }

    /// The app that used a port the last time.
    pub fn last_app(&self, port: u16) -> Option<String> {
        lock(&self.connection)
            .query_row(
                "SELECT app FROM traffic WHERE port = ? ORDER BY minute DESC LIMIT 1",
                [port],
                |row| row.get(0),
            )
            .ok()
    }

    /// Joins the minutes that are no longer shown one by one, and forgets the oldest ones.
    pub fn tidy(&self, now: u64) -> Result<()> {
        let mut connection = lock(&self.connection);
        let change = connection.transaction()?;
        let old = (now / HOUR).saturating_sub(DAY / HOUR + 1) * HOUR;
        let forgotten = now.saturating_sub(DAYS_KEPT * DAY);
        for table in ["traffic", "counts"] {
            change.execute(
                &format!("DELETE FROM {table} WHERE minute < ?"),
                [forgotten as i64],
            )?;
        }
        change.execute_batch(&format!(
            "CREATE TEMP TABLE joined AS
             SELECT app, port, minute - minute % {HOUR} AS hour, SUM(requests), SUM(errors), SUM(received), SUM(sent), SUM(milliseconds)
             FROM traffic WHERE minute < {old} GROUP BY app, port, hour;
             DELETE FROM traffic WHERE minute < {old};
             INSERT INTO traffic SELECT * FROM joined;
             DROP TABLE joined;
             CREATE TEMP TABLE joined AS
             SELECT app, port, minute - minute % {HOUR} AS hour, kind, name, SUM(requests) AS total
             FROM counts WHERE minute < {old} GROUP BY app, port, hour, kind, name;
             DELETE FROM counts WHERE minute < {old};
             INSERT INTO counts SELECT app, port, hour, kind, name, total FROM (
                 SELECT *, ROW_NUMBER() OVER (PARTITION BY app, port, hour, kind ORDER BY total DESC) AS place FROM joined
             ) WHERE kind <> 'path' OR place <= {PATHS_KEPT};
             DROP TABLE joined;"
        ))?;
        change.commit()
    }
}

fn connect(path: &Path) -> Result<Connection> {
    let connection = Connection::open(path)?;
    connection.busy_timeout(BUSY_TIMEOUT)?;
    connection.execute_batch(SCHEMA)?;
    Ok(connection)
}

/// Minutes between this time zone and UTC.
fn offset(connection: &Connection) -> Result<i64> {
    connection.query_row(
        "SELECT (strftime('%s', 'now', 'localtime') - strftime('%s', 'now')) / 60",
        [],
        |row| row.get(0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_end_at_midnight_here() {
        // 23:30 in UTC is 20:30 three hours behind
        let now = 100 * DAY + 23 * HOUR + 30;
        assert_eq!(Period::Month.start(now, 0), 71 * DAY);
        assert_eq!(Period::Month.start(now, -180), 71 * DAY + 3 * HOUR);
        assert_eq!(Period::Month.start(now, 60), 72 * DAY - HOUR);
        assert_eq!(Period::Day.start(now, -180), 100 * DAY);
        assert_eq!(Period::Hour.start(now, 60), now - 59);
    }

    const NOW: u64 = 1_000_000;

    fn minute(requests: u64, visitor: &str) -> Minute {
        let mut minute = Minute::default();
        minute.requests = requests;
        minute.sent = 10;
        minute.milliseconds = requests * 5;
        minute
            .counts
            .insert((Kind::Visitor, visitor.into()), requests);
        minute.counts.insert((Kind::Path, "/".into()), requests);
        minute
    }

    #[test]
    fn adds_up_by_period_and_app() {
        let store = Store::default();
        store
            .add(
                "shop",
                3000,
                &[(NOW, minute(2, "a")), (NOW - 90, minute(3, "b"))],
            )
            .unwrap();
        store.add("shop", 3000, &[(NOW, minute(1, "a"))]).unwrap();
        store
            .add("blog", 4000, &[(NOW - 3 * DAY, minute(7, "a"))])
            .unwrap();

        let hour = store.read(Period::Hour, Some(("shop", 3000)), NOW).unwrap();
        assert_eq!((hour.requests, hour.visitors, hour.bytes_sent), (3, 1, 20));
        assert_eq!(hour.series[59], 3);
        let day = store.read(Period::Day, Some(("shop", 3000)), NOW).unwrap();
        assert_eq!(
            (day.requests, day.visitors, day.average_milliseconds),
            (6, 2, 5)
        );

        let week = store.summary(Period::Week, NOW).unwrap();
        assert_eq!((week.traffic.requests, week.traffic.visitors), (13, 2));
        assert_eq!(week.traffic.series.iter().sum::<u64>(), 13);
        let apps: Vec<_> = week
            .apps
            .iter()
            .map(|app| (app.app.as_str(), app.requests, app.visitors))
            .collect();
        assert_eq!(apps, [("blog", 7, 1), ("shop", 6, 2)]);
        assert_eq!(store.last_app(4000).as_deref(), Some("blog"));
    }

    #[test]
    fn tidying_does_not_change_the_totals() {
        let store = Store::default();
        let old = NOW - 3 * DAY;
        store
            .add(
                "shop",
                3000,
                &[
                    (old, minute(2, "a")),
                    (old + 1, minute(3, "a")),
                    (NOW, minute(1, "b")),
                ],
            )
            .unwrap();
        store
            .add("shop", 3000, &[(NOW - 40 * DAY, minute(9, "c"))])
            .unwrap();
        let before = store.read(Period::Month, None, NOW).unwrap();
        for _ in 0..2 {
            store.tidy(NOW).unwrap();
            let after = store.read(Period::Month, None, NOW).unwrap();
            assert_eq!((after.requests, after.visitors), (6, 2));
            assert_eq!(after.series, before.series);
            assert_eq!(after.paths, before.paths);
        }
        let rows: i64 = lock(&store.connection)
            .query_row("SELECT COUNT(*) FROM traffic", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 2);
    }

    #[test]
    fn several_programs_share_the_file() {
        let folder = std::env::temp_dir().join(format!("localrun-store-{}", std::process::id()));
        let path = folder.join("traffic.db");
        std::thread::scope(|scope| {
            for port in 0..8 {
                let path = path.clone();
                scope.spawn(move || {
                    let store = Store::open(path).unwrap();
                    store.add("shop", port, &[(NOW, minute(2, "a"))]).unwrap();
                });
            }
        });
        let store = Store::open(path).unwrap();
        assert_eq!(store.read(Period::Day, None, NOW).unwrap().requests, 16);
        drop(store);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
