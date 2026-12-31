//! Headless ratatui frame-time harness matching the Blood `marrow` benchmarks.
//!
//! Run:
//!   cargo run --release
//!
//! Uses `TestBackend` (fixed 120x40, no TTY): measures widget construction +
//! layout + buffer diff. It does NOT encode ANSI, while the Blood `TestApp`
//! benchmark also encodes the retained frame. See docs/performance.md.
//!
//! Data is built once; only the per-frame widget tree/window is rebuilt inside
//! the measured closure, matching how the Blood benchmarks prebuild their data
//! and let `data_table` window the visible rows.

use std::hint::black_box;
use std::time::Instant;

use ratatui::backend::TestBackend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, Gauge, List, ListItem, ListState, Paragraph, Row, Sparkline, Table,
    TableState,
};
use ratatui::Terminal;

const WIDTH: u16 = 120;
const HEIGHT: u16 = 40;
const ITERS: usize = 300;
const WARMUP: usize = 40;
const TABLE_ROWS: usize = 2000;
const TABLE_VISIBLE: usize = 36;
const LIST_ITEMS: usize = 500;

fn run_bench<F>(name: &str, terminal: &mut Terminal<TestBackend>, mut draw: F)
where
    F: FnMut(&mut Terminal<TestBackend>),
{
    for _ in 0..WARMUP {
        draw(terminal);
    }
    let mut samples = Vec::with_capacity(ITERS);
    for _ in 0..ITERS {
        let t0 = Instant::now();
        draw(terminal);
        samples.push(t0.elapsed());
    }
    samples.sort();
    let med = samples[samples.len() / 2];
    let p95 = samples[(samples.len() * 95) / 100];
    println!(
        "{:<32} {:>8.2} us/iter   (p95 {:.2} us)",
        name,
        med.as_nanos() as f64 / 1000.0,
        p95.as_nanos() as f64 / 1000.0
    );
    black_box(terminal);
}

fn main() {
    println!("ratatui frame-time comparison (TestBackend {WIDTH}x{HEIGHT}, release)");

    // ---- Dense dashboard data (built once) ----
    let values: Vec<u64> = (0..24).map(|i| (i * 7) % 19 + 1).collect();
    let dense_data: Vec<[String; 4]> = (0..18)
        .map(|r| {
            [
                format!("svc-{r}"),
                format!("eu-{}", r % 4),
                format!("{}", r * 137),
                format!("{}ms", 8 + r % 20),
            ]
        })
        .collect();
    let mut dense_term = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).expect("terminal");
    run_bench("dense_dashboard", &mut dense_term, |t| {
        let rows: Vec<Row> = dense_data
            .iter()
            .map(|c| {
                Row::new(vec![
                    Cell::from(c[0].as_str()),
                    Cell::from(c[1].as_str()),
                    Cell::from(c[2].as_str()),
                    Cell::from(c[3].as_str()),
                ])
            })
            .collect();
        let widths = [
            Constraint::Length(14),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Length(10),
        ];
        t.draw(|f| {
            let chunks = Layout::vertical([
                Constraint::Length(3),
                Constraint::Length(7),
                Constraint::Min(10),
                Constraint::Length(1),
            ])
            .split(f.area());
            f.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::styled("marrow benchmark", Style::default().add_modifier(Modifier::BOLD)),
                    Span::raw("  dense dashboard frame"),
                ]))
                .block(Block::default().borders(Borders::BOTTOM)),
                chunks[0],
            );
            let mid = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(chunks[1]);
            f.render_widget(
                Sparkline::default()
                    .data(&values)
                    .block(Block::default().title("throughput").borders(Borders::ALL)),
                mid[0],
            );
            f.render_widget(Gauge::default().percent(62).label("load"), mid[1]);
            f.render_widget(
                Table::new(rows, widths)
                    .header(
                        Row::new(vec!["Service", "Region", "RPS", "P99"]).style(
                            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                        ),
                    )
                    .block(Block::default().title("services").borders(Borders::ALL)),
                chunks[2],
            );
            f.render_widget(
                Paragraph::new("1-4 tabs  / commands  arrows move  q quit"),
                chunks[3],
            );
        })
        .expect("draw");
    });

    // ---- Windowed 2,000-row table: prebuilt strings, build only visible rows ----
    let table_data: Vec<[String; 5]> = (0..TABLE_ROWS)
        .map(|r| {
            [
                format!("#{r}"),
                format!("item-{r}"),
                format!("team-{}", r % 12),
                "active".to_string(),
                format!("{}m", r % 60),
            ]
        })
        .collect();
    let mut table_state = TableState::default();
    let selected_abs: usize = 120;
    let offset: usize = 100;
    table_state.select(Some(selected_abs - offset));
    let mut table_term = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).expect("terminal");
    run_bench("windowed_table_2000", &mut table_term, |t| {
        let end = (offset + TABLE_VISIBLE).min(TABLE_ROWS);
        let rows: Vec<Row> = table_data[offset..end]
            .iter()
            .enumerate()
            .map(|(rel, c)| {
                let mut row = Row::new(vec![
                    Cell::from(c[0].as_str()),
                    Cell::from(c[1].as_str()),
                    Cell::from(c[2].as_str()),
                    Cell::from(c[3].as_str()),
                    Cell::from(c[4].as_str()),
                ]);
                if offset + rel == selected_abs {
                    row = row.style(Style::default().bg(Color::Blue).fg(Color::White));
                }
                row
            })
            .collect();
        let widths = [
            Constraint::Length(8),
            Constraint::Length(18),
            Constraint::Length(12),
            Constraint::Length(10),
            Constraint::Length(10),
        ];
        t.draw(|f| {
            let table = Table::new(rows, widths)
                .header(Row::new(vec!["ID", "Name", "Owner", "State", "Updated"]))
                .block(Block::default().borders(Borders::ALL));
            f.render_stateful_widget(table, f.area(), &mut table_state);
        })
        .expect("draw");
    });

    // ---- 500-item list: prebuilt strings, build 500 list items per frame ----
    let list_data: Vec<String> = (0..LIST_ITEMS).map(|i| format!("Mailbox item {i}")).collect();
    let mut list_state = ListState::default();
    list_state.select(Some(120));
    let mut list_term = Terminal::new(TestBackend::new(WIDTH, HEIGHT)).expect("terminal");
    run_bench("list_500_built", &mut list_term, |t| {
        let items: Vec<ListItem> = list_data
            .iter()
            .map(|s| ListItem::new(s.as_str()))
            .collect();
        t.draw(|f| {
            let list = List::new(items)
                .highlight_style(Style::default().bg(Color::Blue).fg(Color::White))
                .block(Block::default().borders(Borders::ALL));
            f.render_stateful_widget(list, f.area(), &mut list_state);
        })
        .expect("draw");
    });

    println!("\nMatch against `blood bench -k bench_` on the same machine.");
}
