use bollard::query_parameters::{ListContainersOptionsBuilder, StatsOptionsBuilder};
use bollard::{Docker, secret::ContainerStatsResponse};
use crossterm::{
    ExecutableCommand,
    event::{self, Event, KeyCode},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use futures::stream::StreamExt;
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Layout},
    style::{Color, Style},
    widgets::{Cell, Row, Table, TableState},
};
use std::{
    collections::HashMap,
    io::stdout,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::spawn;
//Hello test
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(unix)]
    let docker = Docker::connect_with_socket_defaults()?;

    let options = Some(ListContainersOptionsBuilder::new().all(false).build());
    let containers = docker.list_containers(options).await?;

    if containers.is_empty() {
        println!("No running containers.");
        return Ok(());
    }

    let stats_map: Arc<Mutex<HashMap<String, ContainerStatsResponse>>> =
        Arc::new(Mutex::new(HashMap::new()));

    for container in &containers {
        let id = container.id.clone().unwrap_or_default();
        let docker = docker.clone();
        let stats_map = Arc::clone(&stats_map);

        spawn(async move {
            let mut stream = docker.stats(
                &id,
                Some(
                    StatsOptionsBuilder::new()
                        .stream(true)
                        .one_shot(false)
                        .build(),
                ),
            );
            while let Some(Ok(stat)) = stream.next().await {
                stats_map.lock().unwrap().insert(id.clone(), stat);
            }
        });
    }

    let mut stdout = stdout();
    enable_raw_mode()?;
    stdout.execute(EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let container_map: HashMap<String, String> = containers
        .iter()
        .map(|c| {
            (
                c.id.clone().unwrap_or_default(),
                c.names.clone().unwrap_or_default().join(", "),
            )
        })
        .collect();

    let tick_rate = Duration::from_millis(1000);

    loop {
        terminal.draw(|f| {
            let size = f.area();
            let chunks = Layout::default()
                .constraints([Constraint::Percentage(100)].as_ref())
                .split(size);

            let stats_map = stats_map.lock().unwrap();

            let rows: Vec<Row> = stats_map
                .iter()
                .map(|(id, stats)| {
                    let name = container_map.get(id).unwrap_or(id);

                    let cpu = calculate_cpu_percent(stats);
                    let (mem_usage, mem_limit) = extract_memory(stats);
                    let mem_percent = (mem_usage as f64 / mem_limit as f64) * 100.0;

                    Row::new(vec![
                        Cell::from(name.clone()),
                        Cell::from(format!("{:.2}%", cpu)),
                        Cell::from(format!(
                            "{} / {} ({:.2}%)",
                            format_bytes(mem_usage),
                            format_bytes(mem_limit),
                            mem_percent
                        )),
                    ])
                })
                .collect();

            let table = Table::new(
                rows,
                [
                    Constraint::Percentage(40),
                    Constraint::Percentage(20),
                    Constraint::Percentage(40),
                ],
            )
            .header(
                Row::new(vec!["Name", "CPU %", "Memory Usage"])
                    .style(Style::default().fg(Color::Yellow)),
            )
            .block(
                ratatui::widgets::Block::default()
                    .title("Docker Stats")
                    .borders(ratatui::widgets::Borders::ALL),
            );

            f.render_stateful_widget(table, chunks[0], &mut TableState::default());
        })?;

        if event::poll(tick_rate)? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
    }

    disable_raw_mode()?;
    terminal.backend_mut().execute(LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

fn calculate_cpu_percent(stats: &ContainerStatsResponse) -> f64 {
    let cpu_stats = match &stats.cpu_stats {
        Some(stats) => stats,
        None => return 0.0,
    };

    let precpu_stats = match &stats.precpu_stats {
        Some(stats) => stats,
        None => return 0.0,
    };

    let cpu_usage = cpu_stats
        .cpu_usage
        .as_ref()
        .map(|u| u.total_usage.unwrap_or(0))
        .unwrap_or(0);
    let precpu_usage = precpu_stats
        .cpu_usage
        .as_ref()
        .map(|u| u.total_usage.unwrap_or(0))
        .unwrap_or(0);
    let cpu_delta = cpu_usage as f64 - precpu_usage as f64;

    let system_cpu = cpu_stats.system_cpu_usage.unwrap_or(0);
    let presystem_cpu = precpu_stats.system_cpu_usage.unwrap_or(0);
    let system_delta = system_cpu as f64 - presystem_cpu as f64;

    let cpu_count = cpu_stats.online_cpus.unwrap_or(1) as f64;

    if system_delta > 0.0 && cpu_delta > 0.0 {
        (cpu_delta / system_delta) * cpu_count * 100.0
    } else {
        0.0
    }
}

fn extract_memory(stats: &ContainerStatsResponse) -> (u64, u64) {
    let mut mem_usage = 0 as u64;
    let mut mem_limit = 1 as u64;
    match &stats.memory_stats {
        Some(memory_stats) => {
            mem_usage = memory_stats.usage.unwrap_or(0);
            mem_limit = memory_stats.limit.unwrap_or(1);
        }
        None => {}
    }
    (mem_usage, mem_limit)
}

fn format_bytes(bytes: u64) -> String {
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < units.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    format!("{:.2} {}", size, units[unit])
}
