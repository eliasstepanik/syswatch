use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph, Table, Row},
    Frame,
};

use crate::app::{App, Availability, GpuVendor, RemoteData};

pub fn draw(f: &mut Frame, app: &App) {
    let area: Rect = f.area();
    let height: u16 = area.height;
    let width: u16 = area.width;

    // Take a snapshot of remote data once at the top
    let remote: RemoteData = app.remote.lock().map(|g| g.clone()).unwrap_or_default();

    // Determine layout mode based on terminal height
    if height < 30 {
        draw_compact(f, app, &remote, area, width);
    } else if height < 50 {
        draw_normal(f, app, &remote, area, width);
    } else {
        draw_expanded(f, app, &remote, area, width);
    }
}

fn draw_compact(f: &mut Frame, app: &App, remote: &RemoteData, area: Rect, _width: u16) {
    // Compact mode: only CPU (overall), Memory, and 1-line summary
    let chunks: Vec<Rect> = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(40),
            Constraint::Percentage(40),
            Constraint::Percentage(20),
        ])
        .split(area)
        .to_vec();

    // CPU panel (overall only)
    draw_cpu_panel_compact(f, app, chunks[0]);

    // Memory panel
    draw_memory_panel(f, app, chunks[1]);

    // Summary line
    draw_summary_line(f, app, remote, chunks[2]);
}

fn draw_normal(f: &mut Frame, app: &App, remote: &RemoteData, area: Rect, width: u16) {
    // Normal mode: all panels, top 10 processes
    let chunks: Vec<Rect> = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(12),
            Constraint::Percentage(13),
            Constraint::Percentage(50),
        ])
        .split(area)
        .to_vec();

    // CPU panel
    draw_cpu_panel(f, app, chunks[0]);

    // Memory panel
    draw_memory_panel(f, app, chunks[1]);

    // GPU panel
    draw_gpu_panel(f, app, chunks[2]);

    // Determine panel visibility
    let show_docker: bool = match remote.docker_status {
        Availability::Unknown => true,
        Availability::Available => true,
        Availability::Unavailable => false,
    };
    let show_llm: bool = remote.llm_servers.is_empty()
        || remote.llm_servers.iter().any(|s| s.available);
    let show_bottom_row: bool = show_docker || show_llm;

    let show_pid_col: bool = width >= 120;
    let show_image_col: bool = width >= 80;

    if show_bottom_row {
        // Process + Disk + Docker + LLM panel (vertical split: 60% top, 40% bottom)
        let bottom_chunks: Vec<Rect> = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(chunks[3])
            .to_vec();

        // Process + Disk (horizontal split: 60% left, 40% right)
        let top_bottom_chunks: Vec<Rect> = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(bottom_chunks[0])
            .to_vec();

        draw_process_table(f, app, top_bottom_chunks[0], 10, show_pid_col);
        draw_disk_io_panel(f, app, top_bottom_chunks[1]);

        // Docker + LLM panel (dynamic split based on visibility)
        match (show_docker, show_llm) {
            (true, true) => {
                let docker_llm_chunks: Vec<Rect> = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .split(bottom_chunks[1])
                    .to_vec();
                draw_docker_panel(f, app, remote, docker_llm_chunks[0], show_image_col);
                draw_llm_panel(f, app, remote, docker_llm_chunks[1]);
            }
            (true, false) => {
                draw_docker_panel(f, app, remote, bottom_chunks[1], show_image_col);
            }
            (false, true) => {
                draw_llm_panel(f, app, remote, bottom_chunks[1]);
            }
            (false, false) => {} // unreachable due to show_bottom_row guard
        }
    } else {
        // No Docker or LLM — give all of chunks[3] to Process + Disk
        let top_bottom_chunks: Vec<Rect> = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(chunks[3])
            .to_vec();

        draw_process_table(f, app, top_bottom_chunks[0], 10, show_pid_col);
        draw_disk_io_panel(f, app, top_bottom_chunks[1]);
    }
}

fn draw_expanded(f: &mut Frame, app: &App, remote: &RemoteData, area: Rect, width: u16) {
    // Expanded mode: all panels, top 20 processes, full details
    let chunks: Vec<Rect> = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(12),
            Constraint::Percentage(13),
            Constraint::Percentage(50),
        ])
        .split(area)
        .to_vec();

    // CPU panel
    draw_cpu_panel(f, app, chunks[0]);

    // Memory panel
    draw_memory_panel(f, app, chunks[1]);

    // GPU panel
    draw_gpu_panel(f, app, chunks[2]);

    // Determine panel visibility
    let show_docker: bool = match remote.docker_status {
        Availability::Unknown => true,
        Availability::Available => true,
        Availability::Unavailable => false,
    };
    let show_llm: bool = remote.llm_servers.is_empty()
        || remote.llm_servers.iter().any(|s| s.available);
    let show_bottom_row: bool = show_docker || show_llm;

    let show_pid_col: bool = width >= 120;
    let show_image_col: bool = width >= 80;

    if show_bottom_row {
        // Process + Disk + Docker + LLM panel (vertical split: 60% top, 40% bottom)
        let bottom_chunks: Vec<Rect> = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(chunks[3])
            .to_vec();

        // Process + Disk (horizontal split: 60% left, 40% right)
        let top_bottom_chunks: Vec<Rect> = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(bottom_chunks[0])
            .to_vec();

        draw_process_table(f, app, top_bottom_chunks[0], 20, show_pid_col);
        draw_disk_io_panel(f, app, top_bottom_chunks[1]);

        // Docker + LLM panel (dynamic split based on visibility)
        match (show_docker, show_llm) {
            (true, true) => {
                let docker_llm_chunks: Vec<Rect> = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .split(bottom_chunks[1])
                    .to_vec();
                draw_docker_panel(f, app, remote, docker_llm_chunks[0], show_image_col);
                draw_llm_panel(f, app, remote, docker_llm_chunks[1]);
            }
            (true, false) => {
                draw_docker_panel(f, app, remote, bottom_chunks[1], show_image_col);
            }
            (false, true) => {
                draw_llm_panel(f, app, remote, bottom_chunks[1]);
            }
            (false, false) => {} // unreachable due to show_bottom_row guard
        }
    } else {
        // No Docker or LLM — give all of chunks[3] to Process + Disk
        let top_bottom_chunks: Vec<Rect> = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
            .split(chunks[3])
            .to_vec();

        draw_process_table(f, app, top_bottom_chunks[0], 20, show_pid_col);
        draw_disk_io_panel(f, app, top_bottom_chunks[1]);
    }
}

fn draw_cpu_panel_compact(f: &mut Frame, app: &App, area: Rect) {
    let block: Block = Block::default()
        .title("CPU")
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    // Overall CPU gauge only
    let overall_pct: f32 = app.cpu_total;
    let overall_ratio: f64 = (overall_pct / 100.0).clamp(0.0, 1.0) as f64;
    let overall_color: Color = if overall_pct < 50.0 {
        Color::Green
    } else if overall_pct < 80.0 {
        Color::Yellow
    } else {
        Color::Red
    };

    let overall_gauge: Gauge = Gauge::default()
        .gauge_style(Style::default().fg(overall_color))
        .ratio(overall_ratio)
        .label(format!("Overall: {:5.1}%", overall_pct));

    f.render_widget(overall_gauge, inner);
}

fn draw_summary_line(f: &mut Frame, app: &App, remote: &RemoteData, area: Rect) {
    let block: Block = Block::default()
        .title("Summary")
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    let process_count: usize = app.processes.len();
    let docker_running: usize = remote
        .docker_containers
        .iter()
        .filter(|c| c.status == "running")
        .count();
    let available_llm_count: usize = remote
        .llm_servers
        .iter()
        .filter(|s| s.available)
        .count();
    let ollama_status: &str = remote
        .llm_servers
        .iter()
        .find(|s| s.name == "Ollama")
        .map(|s| if s.available { "up" } else { "down" })
        .unwrap_or("unknown");

    let summary_text: String = format!(
        "Processes: {} | Docker: {} running | LLM: {} available | Ollama: {}",
        process_count, docker_running, available_llm_count, ollama_status
    );

    let paragraph: Paragraph = Paragraph::new(summary_text)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::White));

    f.render_widget(paragraph, inner);
}

fn draw_cpu_panel(f: &mut Frame, app: &App, area: Rect) {
    let block: Block = Block::default()
        .title("CPU")
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    // Split CPU panel: left for per-core, right for overall
    let cpu_chunks: Vec<Rect> = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(inner)
        .to_vec();

    // Per-core gauges (left side)
    if !app.cpu_usage.is_empty() {
        let core_height: usize = (cpu_chunks[0].height as usize).saturating_sub(1);
        let num_cores: usize = app.cpu_usage.len().min(core_height);

        let core_chunks: Vec<Rect> = Layout::default()
            .direction(Direction::Vertical)
            .constraints(
                (0..num_cores)
                    .map(|_| Constraint::Length(1))
                    .collect::<Vec<_>>(),
            )
            .split(cpu_chunks[0])
            .to_vec();

        for (i, chunk) in core_chunks.iter().enumerate() {
            if i < app.cpu_usage.len() {
                let pct: f32 = app.cpu_usage[i];
                let ratio: f64 = (pct / 100.0).clamp(0.0, 1.0) as f64;
                let color: Color = if pct < 50.0 {
                    Color::Green
                } else if pct < 80.0 {
                    Color::Yellow
                } else {
                    Color::Red
                };

                let gauge: Gauge = Gauge::default()
                    .block(Block::default())
                    .gauge_style(Style::default().fg(color))
                    .ratio(ratio)
                    .label(format!("Core {:2}  {:5.1}%", i, pct));

                f.render_widget(gauge, *chunk);
            }
        }
    }

    // Overall CPU gauge (right side)
    let overall_pct: f32 = app.cpu_total;
    let overall_ratio: f64 = (overall_pct / 100.0).clamp(0.0, 1.0) as f64;
    let overall_color: Color = if overall_pct < 50.0 {
        Color::Green
    } else if overall_pct < 80.0 {
        Color::Yellow
    } else {
        Color::Red
    };

    let overall_gauge: Gauge = Gauge::default()
        .block(Block::default().title("Total"))
        .gauge_style(Style::default().fg(overall_color))
        .ratio(overall_ratio)
        .label(format!("{:5.1}%", overall_pct));

    f.render_widget(overall_gauge, cpu_chunks[1]);
}

fn draw_memory_panel(f: &mut Frame, app: &App, area: Rect) {
    let block: Block = Block::default()
        .title("Memory")
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    let mem_used_gib: f64 = app.mem_used as f64 / (1024.0 * 1024.0 * 1024.0);
    let mem_total_gib: f64 = app.mem_total as f64 / (1024.0 * 1024.0 * 1024.0);
    let mem_pct: f64 = (app.mem_used as f64 / app.mem_total.max(1) as f64) * 100.0;

    let ratio: f64 = (app.mem_used as f64 / app.mem_total.max(1) as f64).clamp(0.0, 1.0);
    let color: Color = if mem_pct < 60.0 {
        Color::Green
    } else if mem_pct < 85.0 {
        Color::Yellow
    } else {
        Color::Red
    };

    let gauge: Gauge = Gauge::default()
        .gauge_style(Style::default().fg(color))
        .ratio(ratio)
        .label(format!(
            "RAM  {:.1} GiB / {:.1} GiB  ({:.1}%)",
            mem_used_gib, mem_total_gib, mem_pct
        ));

    f.render_widget(gauge, inner);
}

fn draw_process_table(f: &mut Frame, app: &App, area: Rect, max_processes: usize, show_pid_col: bool) {
    let title: String = format!("Processes (Top {} by CPU)", max_processes);
    let block: Block = Block::default()
        .title(title)
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    let header_style: Style = Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED);

    let header_cells: Vec<&str> = if show_pid_col {
        vec!["PID", "Name", "CPU%", "MEM%"]
    } else {
        vec!["Name", "CPU%", "MEM%"]
    };

    let header: Row = Row::new(header_cells)
        .style(header_style);

    let rows: Vec<Row> = app
        .processes
        .iter()
        .take(max_processes)
        .map(|proc| {
            let cpu_color: Color = if proc.cpu_pct < 10.0 {
                Color::Green
            } else if proc.cpu_pct < 50.0 {
                Color::Yellow
            } else {
                Color::Red
            };

            let name: String = if proc.name.len() > 15 {
                format!("{}…", &proc.name[..14])
            } else {
                proc.name.clone()
            };

            let cells: Vec<String> = if show_pid_col {
                vec![
                    format!("{}", proc.pid),
                    name,
                    format!("{:6.1}%", proc.cpu_pct),
                    format!("{:6.1}%", proc.mem_pct),
                ]
            } else {
                vec![
                    name,
                    format!("{:6.1}%", proc.cpu_pct),
                    format!("{:6.1}%", proc.mem_pct),
                ]
            };

            Row::new(cells).style(Style::default().fg(cpu_color))
        })
        .collect();

    let constraints: Vec<Constraint> = if show_pid_col {
        vec![
            Constraint::Length(6),
            Constraint::Length(20),
            Constraint::Length(8),
            Constraint::Length(8),
        ]
    } else {
        vec![
            Constraint::Length(20),
            Constraint::Length(8),
            Constraint::Length(8),
        ]
    };

    let table: Table = Table::new(rows, constraints)
        .header(header);

    f.render_widget(table, inner);
}

fn fmt_rate(bytes_per_sec: u64) -> String {
    if bytes_per_sec < 1024 {
        format!("{} B/s", bytes_per_sec)
    } else if bytes_per_sec < 1_048_576 {
        format!("{:.1} KB/s", bytes_per_sec as f64 / 1024.0)
    } else {
        format!("{:.1} MB/s", bytes_per_sec as f64 / 1_048_576.0)
    }
}

fn draw_gpu_panel(f: &mut Frame, app: &App, area: Rect) {
    let block: Block = Block::default()
        .title("GPU")
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    if app.gpus.is_empty() {
        let no_gpu: Paragraph = Paragraph::new("No GPU detected")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::DarkGray));
        f.render_widget(no_gpu, inner);
        return;
    }

    let gpu_height: usize = (inner.height as usize).saturating_sub(1);
    let num_gpus: usize = app.gpus.len().min(gpu_height);

    let gpu_chunks: Vec<Rect> = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            (0..num_gpus)
                .map(|_| Constraint::Length(1))
                .collect::<Vec<_>>(),
        )
        .split(inner)
        .to_vec();

    for (i, chunk) in gpu_chunks.iter().enumerate() {
        if i < app.gpus.len() {
            let gpu = &app.gpus[i];
            let vendor_color: Color = match gpu.vendor {
                GpuVendor::Nvidia => Color::Cyan,
                GpuVendor::Amd => Color::Red,
                GpuVendor::Unknown => Color::White,
            };

            let util_ratio: f64 = (gpu.utilization as f64 / 100.0).clamp(0.0, 1.0);

            let gtt_str: String = if gpu.gtt_used_mb > 0 {
                format!(" GTT:{:6}MB", gpu.gtt_used_mb)
            } else {
                String::new()
            };
            let label: String = format!(
                "{:20} Util:{:3}% VRAM:{:5}MB/{:5}MB{} Temp:{}°C",
                gpu.name, gpu.utilization, gpu.vram_used_mb, gpu.vram_total_mb, gtt_str, gpu.temperature
            );

            let gauge: Gauge = Gauge::default()
                .block(Block::default())
                .gauge_style(Style::default().fg(vendor_color))
                .ratio(util_ratio)
                .label(label);

            f.render_widget(gauge, *chunk);
        }
    }
}

fn draw_disk_io_panel(f: &mut Frame, app: &App, area: Rect) {
    let block: Block = Block::default()
        .title("Disk I/O")
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    let header_style: Style = Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED);

    let header: Row = Row::new(vec!["Drive", "Read", "Write"])
        .style(header_style);

    let rows: Vec<Row> = app
        .disks
        .iter()
        .map(|disk| {
            let cells: Vec<String> = vec![
                disk.name.clone(),
                fmt_rate(disk.read_rate),
                fmt_rate(disk.write_rate),
            ];
            Row::new(cells)
        })
        .collect();

    let table: Table = Table::new(
        rows,
        [
            Constraint::Length(20),
            Constraint::Length(12),
            Constraint::Length(12),
        ],
    )
    .header(header);

    f.render_widget(table, inner);
}

fn draw_docker_panel(f: &mut Frame, _app: &App, remote: &RemoteData, area: Rect, show_image_col: bool) {
    let title: String = match remote.docker_status {
        Availability::Unknown => "Docker — connecting…".to_string(),
        Availability::Available => {
            let running: usize = remote.docker_containers.iter().filter(|c| c.status == "running").count();
            let stopped: usize = remote.docker_containers.len() - running;
            format!("Docker — {} running / {} stopped", running, stopped)
        }
        Availability::Unavailable => "Docker — unavailable".to_string(),
    };

    let block: Block = Block::default()
        .title(title)
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    match remote.docker_status {
        Availability::Unknown => {
            let msg: Paragraph = Paragraph::new("Connecting…")
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::DarkGray));
            f.render_widget(msg, inner);
            return;
        }
        Availability::Unavailable => {
            let msg: Paragraph = Paragraph::new("Docker daemon not available")
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::DarkGray));
            f.render_widget(msg, inner);
            return;
        }
        Availability::Available => {}
    }

    if remote.docker_containers.is_empty() {
        let msg: Paragraph = Paragraph::new("No containers found")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::DarkGray));
        f.render_widget(msg, inner);
        return;
    }

    let header_style: Style = Style::default()
        .fg(Color::White)
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED);

    let header_cells: Vec<&str> = if show_image_col {
        vec!["Name", "Image", "Status", "CPU%", "Memory"]
    } else {
        vec!["Name", "Status", "CPU%", "Memory"]
    };

    let header: Row = Row::new(header_cells)
        .style(header_style);

    let rows: Vec<Row> = remote
        .docker_containers
        .iter()
        .map(|container| {
            let status_color: Color = match container.status.as_str() {
                "running" => Color::Green,
                "paused" => Color::Yellow,
                "exited" | "stopped" => Color::Red,
                _ => Color::Gray,
            };

            let name: String = if container.name.len() > 20 {
                format!("{}…", &container.name[..19])
            } else {
                container.name.clone()
            };

            let image: String = if container.image.len() > 25 {
                format!("{}…", &container.image[..24])
            } else {
                container.image.clone()
            };

            let cpu_str: String = format!("{:.1}%", container.cpu_percent);
            let mem_str: String = format!("{} MB / {} MB", container.mem_used_mb, container.mem_limit_mb);

            let cells: Vec<String> = if show_image_col {
                vec![name, image, container.status.clone(), cpu_str, mem_str]
            } else {
                vec![name, container.status.clone(), cpu_str, mem_str]
            };

            Row::new(cells).style(Style::default().fg(status_color))
        })
        .collect();

    let constraints: Vec<Constraint> = if show_image_col {
        vec![
            Constraint::Length(20),
            Constraint::Length(25),
            Constraint::Length(10),
            Constraint::Length(8),
            Constraint::Percentage(100),
        ]
    } else {
        vec![
            Constraint::Length(20),
            Constraint::Length(10),
            Constraint::Length(8),
            Constraint::Percentage(100),
        ]
    };

    let table: Table = Table::new(rows, constraints)
        .header(header);

    f.render_widget(table, inner);
}

fn draw_llm_panel(f: &mut Frame, _app: &App, remote: &RemoteData, area: Rect) {
    let block: Block = Block::default()
        .title("LLM Servers")
        .borders(Borders::ALL);

    let inner: Rect = block.inner(area);
    f.render_widget(block, area);

    if remote.llm_servers.is_empty() {
        let msg: Paragraph = Paragraph::new("Connecting…")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::DarkGray));
        f.render_widget(msg, inner);
        return;
    }

    let available_servers: Vec<&crate::app::LlmServerInfo> = remote
        .llm_servers
        .iter()
        .filter(|s| s.available)
        .collect();

    if available_servers.is_empty() {
        let msg: Paragraph = Paragraph::new("No LLM servers available")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::DarkGray));
        f.render_widget(msg, inner);
        return;
    }

    let mut lines: Vec<Line> = Vec::new();

    for server in available_servers {
        // Server status line: "● ServerName  [up]"
        let status_indicator: Span = Span::styled("● ", Style::default().fg(Color::Green));
        let status_text: Span = Span::styled("[up]", Style::default().fg(Color::Green));

        let server_line: Line = Line::from(vec![
            status_indicator,
            Span::raw(format!("{}  ", server.name)),
            status_text,
        ]);
        lines.push(server_line);

        // Model list
        if server.models.is_empty() {
            let no_models: Line = Line::from(Span::styled(
                "  (no models loaded)",
                Style::default().fg(Color::DarkGray),
            ));
            lines.push(no_models);
        } else {
            for model in &server.models {
                let mem_str: String = match (model.vram_mb, model.gtt_mb) {
                    (0, 0) => String::new(),
                    (v, 0) => format!("  VRAM: {} MB", v),
                    (0, g) => format!("  Shared RAM: {} MB", g),
                    (v, g) => format!("  VRAM: {} MB  Shared RAM: {} MB", v, g),
                };
                let model_line: Line = Line::from(Span::styled(
                    format!("  {}{}", model.name, mem_str),
                    Style::default().fg(Color::Cyan),
                ));
                lines.push(model_line);
            }
        }
    }

    let paragraph: Paragraph = Paragraph::new(lines);
    f.render_widget(paragraph, inner);
}
