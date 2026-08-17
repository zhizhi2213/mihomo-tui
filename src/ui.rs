use crate::app::{format_bytes, App, RightTab};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, BorderType, Borders, Cell, Clear, List, ListItem, Paragraph, Row,
        Sparkline, Table, Tabs, Wrap,
    },
    Frame,
};

pub fn draw_ui(f: &mut Frame, app: &App) {
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Top Header Bar
            Constraint::Min(0),    // Main Multi-Panel Area (Lazygit Style)
            Constraint::Length(3), // Bottom Command Bar
        ])
        .split(f.area());

    draw_header(f, app, main_chunks[0]);
    draw_lazygit_body(f, app, main_chunks[1]);
    draw_footer(f, app, main_chunks[2]);

    // Modals & Overlays
    if app.show_help_modal {
        draw_help_modal(f);
    } else if app.is_importing_config {
        draw_import_modal(f, app);
    } else if app.is_selecting_config {
        draw_config_modal(f, app);
    } else if !app.is_running && app.show_startup_prompt {
        draw_startup_modal(f, app);
    }
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let status_badge = if app.is_running {
        Span::styled(
            " [🟢 核心运行中] ",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )
    } else {
        Span::styled(
            " [🔴 核心未运行] ",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )
    };

    let active_cfg_name = std::path::Path::new(&app.active_config_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("config.yaml");

    let header_line = Line::from(vec![
        Span::styled(
            " ⚡ MIHOMO TUI DASHBOARD ",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ),
        status_badge,
        Span::styled(
            format!(" 📁 配置: {} ", active_cfg_name),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled(
            " (按 '?' 查看快捷键帮助) ",
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let p = Paragraph::new(header_line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(Color::Cyan)),
    );

    f.render_widget(p, area);
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let content = if let Some(status) = app.get_status() {
        Line::from(vec![
            Span::styled("📢 ", Style::default().fg(Color::Yellow)),
            Span::styled(
                status,
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
        ])
    } else {
        Line::from(vec![
            Span::styled("[1-3]", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(" 左栏焦点 | "),
            Span::styled("[4-7]", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw(" 右栏切换 | "),
            Span::styled("[Tab/h/l]", Style::default().fg(Color::Yellow)),
            Span::raw(" 切换面板 | "),
            Span::styled("[j/k]", Style::default().fg(Color::Yellow)),
            Span::raw(" 移动 | "),
            Span::styled("[Space/Enter]", Style::default().fg(Color::Green)),
            Span::raw(" 切换 | "),
            Span::styled("[t]", Style::default().fg(Color::Yellow)),
            Span::raw(" 测速 | "),
            Span::styled("[c]", Style::default().fg(Color::Yellow)),
            Span::raw(" 换配置 | "),
            Span::styled("[?]", Style::default().fg(Color::Magenta)),
            Span::raw(" 帮助 | "),
            Span::styled("[q]", Style::default().fg(Color::Red)),
            Span::raw(" 退出"),
        ])
    };

    let p = Paragraph::new(content)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::DarkGray)),
        )
        .wrap(Wrap { trim: true });

    f.render_widget(p, area);
}

fn draw_lazygit_body(f: &mut Frame, app: &App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(34), Constraint::Percentage(66)])
        .split(area);

    // Left Column (Panels 1, 2, 3)
    let left_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(10), // Panel 1: Status & Traffic
            Constraint::Min(8),     // Panel 2: Proxy Groups
            Constraint::Length(11), // Panel 3: Quick Config
        ])
        .split(cols[0]);

    draw_panel_status(f, app, left_rows[0]);
    draw_panel_groups(f, app, left_rows[1]);
    draw_panel_config(f, app, left_rows[2]);

    // Right Column (Main View: Tabs 4..7)
    draw_right_main_panel(f, app, cols[1]);
}

// ==================== PANEL 1: STATUS & TRAFFIC ====================

fn draw_panel_status(f: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_panel == 1;
    let border_style = if is_focused {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(4), Constraint::Min(0)])
        .split(area);

    // Mini Sparklines
    let spark_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    let up_spark = Sparkline::default()
        .block(
            Block::default()
                .title(format!(" ⬆ {}/s ", format_bytes(app.current_up_rate)))
                .borders(Borders::NONE),
        )
        .data(&app.upload_history)
        .style(Style::default().fg(Color::Green));
    f.render_widget(up_spark, spark_chunks[0]);

    let down_spark = Sparkline::default()
        .block(
            Block::default()
                .title(format!(" ⬇ {}/s ", format_bytes(app.current_down_rate)))
                .borders(Borders::NONE),
        )
        .data(&app.download_history)
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(down_spark, spark_chunks[1]);

    // Info lines
    let tun_enable = app.configs.tun.as_ref().and_then(|t| t.enable).unwrap_or(false);
    let mode = app.configs.mode.as_deref().unwrap_or("rule").to_uppercase();

    let text = vec![
        Line::from(vec![
            Span::styled("• 内存: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{:.1} MB", app.memory_mb),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" | 连接: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{}", app.connections.connections.len()),
                Style::default().fg(Color::Green),
            ),
        ]),
        Line::from(vec![
            Span::styled("• 模式: ", Style::default().fg(Color::DarkGray)),
            Span::styled(mode, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::styled(" | TUN: ", Style::default().fg(Color::DarkGray)),
            if tun_enable {
                Span::styled("🟢 开", Style::default().fg(Color::Green))
            } else {
                Span::styled("⚪️ 关", Style::default().fg(Color::DarkGray))
            },
        ]),
        Line::from(vec![
            Span::styled("• 总流量: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("↑{} ↓{}", format_bytes(app.connections.upload_total), format_bytes(app.connections.download_total)),
                Style::default().fg(Color::DarkGray),
            ),
        ]),
    ];

    let p = Paragraph::new(text);
    f.render_widget(p, chunks[1]);

    let title = if is_focused {
        " [ 1 📊 状态与实时流量 ] "
    } else {
        " 1 📊 状态与实时流量 "
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
        .title(title);

    f.render_widget(block, area);
}

// ==================== PANEL 2: PROXY GROUPS ====================

fn draw_panel_groups(f: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_panel == 2;
    let border_style = if is_focused {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let groups = app.get_sorted_groups();
    let current_group_idx = app.group_index.min(groups.len().saturating_sub(1));

    let items: Vec<ListItem> = groups
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let item = app.proxies.get(g);
            let now = item.and_then(|p| p.now.as_deref()).unwrap_or("");
            let is_selected = i == current_group_idx;

            let marker = if is_selected { "▶ " } else { "  " };

            let content = Line::from(vec![
                Span::styled(
                    marker,
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:<16}", g),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!(" ({})", now), Style::default().fg(Color::DarkGray)),
            ]);

            let style = if is_selected && is_focused {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Green)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(content).style(style)
        })
        .collect();

    let title = if is_focused {
        " [ 2 📁 策略组列表 (Groups) ] "
    } else {
        " 2 📁 策略组列表 (Groups) "
    };

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .title(title),
    );

    f.render_widget(list, area);
}

// ==================== PANEL 3: QUICK CONFIG ====================

fn draw_panel_config(f: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focused_panel == 3;
    let border_style = if is_focused {
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let tun_enable = app.configs.tun.as_ref().and_then(|t| t.enable).unwrap_or(false);

    let items = vec![
        "📁 切换/热重载配置文件 (c)".to_string(),
        "➕ 导入外部 YAML 配置 (a)".to_string(),
        format!("🛡️  TUN 模式: {} (T)", if tun_enable { "🟢 开启" } else { "⚪️ 关闭" }),
        "🎯 规则分流 (RULE)".to_string(),
        "🌍 全局代理 (GLOBAL)".to_string(),
        "⚡ 全局直连 (DIRECT)".to_string(),
        "🔄 重启核心 (r)".to_string(),
        if app.is_running { "🔴 停止核心" } else { "🟢 启动核心" }.to_string(),
        "🧹 清空连接 (C)".to_string(),
    ];

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let is_selected = i == app.config_index;
            let marker = if is_selected { "▶ " } else { "  " };

            let content = Line::from(vec![
                Span::styled(marker, Style::default().fg(Color::Yellow)),
                Span::raw(item.clone()),
            ]);

            let style = if is_selected && is_focused {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Green)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(content).style(style)
        })
        .collect();

    let title = if is_focused {
        " [ 3 ⚙️ 核心设置 (Config) ] "
    } else {
        " 3 ⚙️ 核心设置 (Config) "
    };

    let list = List::new(list_items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(border_style)
            .title(title),
    );

    f.render_widget(list, area);
}

// ==================== RIGHT MAIN VIEW: TABS 4..7 ====================

fn draw_right_main_panel(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let is_focused = app.focused_panel == 4;

    // Right Tab Bar
    let tab_titles = vec![
        RightTab::Nodes.title(),
        RightTab::Connections.title(),
        RightTab::Rules.title(),
        RightTab::Logs.title(),
    ];

    let selected_tab_idx = match app.right_tab {
        RightTab::Nodes => 0,
        RightTab::Connections => 1,
        RightTab::Rules => 2,
        RightTab::Logs => 3,
    };

    let titles: Vec<Line> = tab_titles
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let style = if i == selected_tab_idx {
                if is_focused {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Green)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                }
            } else {
                Style::default().fg(Color::DarkGray)
            };
            Line::from(Span::styled(format!(" {} ", t), style))
        })
        .collect();

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(if is_focused {
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::DarkGray)
                }),
        )
        .select(selected_tab_idx);

    f.render_widget(tabs, chunks[0]);

    match app.right_tab {
        RightTab::Nodes => draw_right_nodes(f, app, chunks[1], is_focused),
        RightTab::Connections => draw_right_connections(f, app, chunks[1], is_focused),
        RightTab::Rules => draw_right_rules(f, app, chunks[1], is_focused),
        RightTab::Logs => draw_right_logs(f, app, chunks[1], is_focused),
    }
}

fn draw_right_nodes(f: &mut Frame, app: &App, area: Rect, is_focused: bool) {
    let groups = app.get_sorted_groups();
    if groups.is_empty() {
        let p = Paragraph::new("正在加载策略组与节点数据...").block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded),
        );
        f.render_widget(p, area);
        return;
    }

    let current_group_idx = app.group_index.min(groups.len().saturating_sub(1));
    let current_group_name = &groups[current_group_idx];

    let nodes = app
        .proxies
        .get(current_group_name)
        .and_then(|g| g.all.as_ref())
        .cloned()
        .unwrap_or_default();
    let current_active_node = app
        .proxies
        .get(current_group_name)
        .and_then(|g| g.now.as_deref())
        .unwrap_or("");

    let items: Vec<ListItem> = nodes
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let p_info = app.proxies.get(node);
            let delay = p_info
                .and_then(|p| p.history.as_ref())
                .and_then(|h| h.last())
                .map(|h| h.delay)
                .unwrap_or(0);

            let (delay_str, delay_color) = if delay > 0 {
                if delay < 150 {
                    (format!("{:>5} ms", delay), Color::Green)
                } else if delay < 300 {
                    (format!("{:>5} ms", delay), Color::Yellow)
                } else {
                    (format!("{:>5} ms", delay), Color::Red)
                }
            } else {
                ("   未测速".to_string(), Color::DarkGray)
            };

            let is_selected = i == app.node_index;
            let is_active = node.as_str() == current_active_node;

            let marker = if is_active { "✓ " } else { "  " };

            let content = Line::from(vec![
                Span::styled(
                    marker,
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:<38}", node),
                    if is_active {
                        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    },
                ),
                Span::styled(
                    format!("[{}]", delay_str),
                    Style::default().fg(delay_color).add_modifier(Modifier::BOLD),
                ),
            ]);

            let style = if is_selected && is_focused {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Green)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(content).style(style)
        })
        .collect();

    let title = format!(
        " 🚀 [{}] 节点列表 (当前选中: {}) [Space/Enter 切换 | t 测速] ",
        current_group_name, current_active_node
    );

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(if is_focused {
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            })
            .title(title),
    );

    f.render_widget(list, area);
}

fn draw_right_connections(f: &mut Frame, app: &App, area: Rect, is_focused: bool) {
    let conns = &app.connections.connections;
    if conns.is_empty() {
        let p = Paragraph::new("当前无活跃网络连接").block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" 🔗 活跃连接 "),
        );
        f.render_widget(p, area);
        return;
    }

    let header = Row::new(vec![
        Cell::from("目标主机 / IP"),
        Cell::from("进程 / 协议"),
        Cell::from("命中规则"),
        Cell::from("上传"),
        Cell::from("下载"),
        Cell::from("走向链"),
    ])
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .bottom_margin(1);

    let rows: Vec<Row> = conns
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let host = c
                .metadata
                .host
                .as_deref()
                .or(c.metadata.destination_ip.as_deref())
                .unwrap_or("unknown");
            let port = c.metadata.destination_port.as_deref().unwrap_or("");
            let target = format!("{}:{}", host, port);

            let proc = c
                .metadata
                .process_path
                .as_deref()
                .and_then(|p| p.split('/').last())
                .unwrap_or(c.metadata.network.as_deref().unwrap_or(""));

            let rule = c.rule.as_deref().unwrap_or("");
            let chains = c.chains.join("->");

            let row = Row::new(vec![
                Cell::from(target),
                Cell::from(proc.to_string()),
                Cell::from(rule.to_string()),
                Cell::from(format_bytes(c.upload)),
                Cell::from(format_bytes(c.download)),
                Cell::from(chains),
            ]);

            if i == app.conn_index && is_focused {
                row.style(
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                )
            } else if i == app.conn_index {
                row.style(
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                row
            }
        })
        .collect();

    let widths = [
        Constraint::Percentage(26),
        Constraint::Percentage(16),
        Constraint::Percentage(16),
        Constraint::Percentage(10),
        Constraint::Percentage(10),
        Constraint::Percentage(22),
    ];

    let title = format!(
        " 🔗 活跃连接 ({} 个) [按 d 切断选中 / 按 C 清空全部] ",
        conns.len()
    );

    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(if is_focused {
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::DarkGray)
                })
                .title(title),
        );

    f.render_widget(table, area);
}

fn draw_right_rules(f: &mut Frame, app: &App, area: Rect, is_focused: bool) {
    let rules = &app.rules;
    if rules.is_empty() {
        let p = Paragraph::new("正在加载分流规则...").block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded),
        );
        f.render_widget(p, area);
        return;
    }

    let header = Row::new(vec![
        Cell::from("类型 (Type)"),
        Cell::from("匹配内容 (Payload)"),
        Cell::from("目标策略走向 (Proxy)"),
    ])
    .style(
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .bottom_margin(1);

    let rows: Vec<Row> = rules
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let row = Row::new(vec![
                Cell::from(r.rule_type.clone()),
                Cell::from(r.payload.clone()),
                Cell::from(r.proxy.clone()),
            ]);
            if i == app.rule_index && is_focused {
                row.style(
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                )
            } else if i == app.rule_index {
                row.style(
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                row
            }
        })
        .collect();

    let widths = [
        Constraint::Percentage(20),
        Constraint::Percentage(50),
        Constraint::Percentage(30),
    ];

    let title = format!(" 📜 分流规则列表 ({} 条) ", rules.len());
    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(if is_focused {
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::DarkGray)
                })
                .title(title),
        );

    f.render_widget(table, area);
}

fn draw_right_logs(f: &mut Frame, _app: &App, area: Rect, is_focused: bool) {
    let log_file = "/tmp/mihomo_run.log";
    let content = std::fs::read_to_string(log_file).unwrap_or_default();
    let text: Vec<Line> = content
        .lines()
        .rev()
        .take(area.height as usize)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|l| Line::from(Span::styled(l.to_string(), Style::default().fg(Color::DarkGray))))
        .collect();

    let p = Paragraph::new(text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(if is_focused {
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            })
            .title(" 📑 实时运行日志 (/tmp/mihomo_run.log) "),
    );
    f.render_widget(p, area);
}

// ==================== MODALS & HELP ====================

fn draw_help_modal(f: &mut Frame) {
    let area = centered_rect(65, 70, f.area());
    f.render_widget(Clear, area);

    let text = vec![
        Line::from(Span::styled(
            "⚡ Mihomo TUI 快捷键速查手册 (Lazygit Style)",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from("──────────────────────────────────────────────────────────"),
        Line::from(vec![
            Span::styled(" 1 ~ 3       ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("直接跳转左侧面板 (1:状态流量, 2:策略组, 3:设置)"),
        ]),
        Line::from(vec![
            Span::styled(" 4 ~ 7       ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("直接跳转右侧主面板 (4:节点, 5:连接, 6:规则, 7:日志)"),
        ]),
        Line::from(vec![
            Span::styled(" Tab / h / l ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("在左侧栏与右侧主视图之间切换焦点"),
        ]),
        Line::from(vec![
            Span::styled(" j / k (↑/↓) ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::raw("在当前活动面板中上下移动光标"),
        ]),
        Line::from(vec![
            Span::styled(" Space/Enter ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw("确认切换节点 / 执行控制项 (类似 Lazygit)"),
        ]),
        Line::from(vec![
            Span::styled(" t           ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw("对当前策略组发起批量健康延迟测速 (Ping)"),
        ]),
        Line::from(vec![
            Span::styled(" T           ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw("全局一键开启 / 关闭 TUN 虚拟网卡模式"),
        ]),
        Line::from(vec![
            Span::styled(" c           ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw("呼出本地 YAML 配置文件选择器 (热重载)"),
        ]),
        Line::from(vec![
            Span::styled(" a           ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw("导入新的外部 YAML 配置文件并热重载生效"),
        ]),
        Line::from(vec![
            Span::styled(" d           ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::raw("切断选中的单条网络连接 (在连接面板)"),
        ]),
        Line::from(vec![
            Span::styled(" C (大写)    ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::raw("一键清空断开所有活跃网络连接"),
        ]),
        Line::from(vec![
            Span::styled(" r           ", Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD)),
            Span::raw("一键同步配置并重启核心 (Restart)"),
        ]),
        Line::from(vec![
            Span::styled(" s           ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw("核心未运行时快速一键启动核心"),
        ]),
        Line::from(vec![
            Span::styled(" ?           ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw("打开 / 关闭本快捷键帮助窗口"),
        ]),
        Line::from(vec![
            Span::styled(" q / ESC     ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::raw("退出控制台 / 关闭弹窗"),
        ]),
        Line::from("──────────────────────────────────────────────────────────"),
        Line::from(Span::styled(
            "[ 按任意键或 ESC 关闭帮助窗口 ]",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let p = Paragraph::new(text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Double)
            .title(" 📖 快捷键速查 (Help) ")
            .border_style(Style::default().fg(Color::Yellow)),
    );

    f.render_widget(p, area);
}

fn draw_config_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 50, f.area());
    f.render_widget(Clear, area);

    let mut items: Vec<ListItem> = app
        .available_configs
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let is_active = c.path == app.active_config_path;
            let marker = if is_active { "✓ " } else { "  " };
            let size_str = format_bytes(c.size_bytes);
            let content = Line::from(vec![
                Span::styled(
                    marker,
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!("{:<28}", c.name),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("[{:>7}]", size_str), Style::default().fg(Color::DarkGray)),
            ]);

            let style = if i == app.selected_config_idx {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else if is_active {
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(content).style(style)
        })
        .collect();

    let add_idx = app.available_configs.len();
    let add_style = if app.selected_config_idx == add_idx {
        Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::Green)
    };
    items.push(ListItem::new(" ➕ [导入/添加新的 YAML 配置文件... (或按 a 键)]").style(add_style));

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Double)
            .title(" 📁 本地 YAML 配置文件列表 (~/.config/mihomo) [Enter选择 / a添加 / ESC取消] ")
            .border_style(Style::default().fg(Color::Yellow)),
    );

    f.render_widget(list, area);
}

fn draw_import_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(65, 25, f.area());
    f.render_widget(Clear, area);

    let text = vec![
        Line::from("请输入或粘贴本地 YAML 配置文件的完整路径:"),
        Line::from(Span::styled(
            "例如: ~/Downloads/config.yaml 或 /Users/xxx/my_clash.yaml",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled(" 路径 > ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{}_", app.import_input_buffer),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "[Enter 确认导入并热重载 / ESC 取消返回]",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let p = Paragraph::new(text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Double)
            .title(" ➕ 导入/添加自定义 YAML 配置 "),
    );

    f.render_widget(p, area);
}

fn draw_startup_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 45, f.area());
    f.render_widget(Clear, area);

    let active_cfg_name = std::path::Path::new(&app.active_config_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("config.yaml");

    let text = vec![
        Line::from(Span::styled(
            "🔴 检测到 Mihomo 代理核心当前未在运行",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("当前指定配置: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("📁 {}", active_cfg_name),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled(
                " [ 🟢 按 Enter 或 s 立即启动核心 ] ",
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("• 按 ", Style::default().fg(Color::DarkGray)),
            Span::styled("c", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(" 键: 选择其他 YAML 配置文件启动", Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(vec![
            Span::styled("• 按 ", Style::default().fg(Color::DarkGray)),
            Span::styled("a", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled(" 键: 导入新的本地 YAML 配置文件", Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(vec![
            Span::styled("• 按 ", Style::default().fg(Color::DarkGray)),
            Span::styled("q / ESC", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::styled(" 键: 退出控制台", Style::default().fg(Color::DarkGray)),
        ]),
    ];

    let p = Paragraph::new(text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Double)
            .title(" ⚡ 核心启动引导 ")
            .border_style(Style::default().fg(Color::Cyan)),
    );

    f.render_widget(p, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
