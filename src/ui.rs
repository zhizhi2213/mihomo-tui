use crate::app::{format_bytes, App, Tab};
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
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header & Tabs
            Constraint::Min(0),    // Main Content Area
            Constraint::Length(3), // Footer / Status Bar
        ])
        .split(f.area());

    draw_header(f, app, chunks[0]);

    match app.active_tab {
        Tab::Overview => draw_overview(f, app, chunks[1]),
        Tab::Proxies => draw_proxies(f, app, chunks[1]),
        Tab::Connections => draw_connections(f, app, chunks[1]),
        Tab::Rules => draw_rules(f, app, chunks[1]),
        Tab::Logs => draw_logs(f, app, chunks[1]),
        Tab::Config => draw_config(f, app, chunks[1]),
    }

    draw_footer(f, app, chunks[2]);

    if app.is_importing_config {
        draw_import_modal(f, app);
    } else if app.is_selecting_config {
        draw_config_modal(f, app);
    } else if !app.is_running && app.show_startup_prompt {
        draw_startup_modal(f, app);
    }
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let titles: Vec<Line> = Tab::all()
        .iter()
        .map(|t| {
            let style = if *t == app.active_tab {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            Line::from(vec![Span::styled(format!(" {} ", t.title()), style)])
        })
        .collect();

    let status_text = if app.is_running {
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

    let title_line = Line::from(vec![
        Span::styled(
            " ⚡ MIHOMO METACUBEXD 终端控制台 ",
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        ),
        status_text,
    ]);

    let tabs = Tabs::new(titles)
        .block(
            Block::default()
                .title(title_line)
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .select(app.active_tab.index())
        .highlight_style(Style::default().fg(Color::Yellow));

    f.render_widget(tabs, area);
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
            Span::styled("[Tab/1-6]", Style::default().fg(Color::Cyan)),
            Span::raw(" 切换页面 | "),
            Span::styled("[↑↓/jk]", Style::default().fg(Color::Cyan)),
            Span::raw(" 导航 | "),
            Span::styled("[Enter]", Style::default().fg(Color::Cyan)),
            Span::raw(" 确认 | "),
            Span::styled("[c]", Style::default().fg(Color::Yellow)),
            Span::raw(" 切换配置 | "),
            Span::styled("[a]", Style::default().fg(Color::Green)),
            Span::raw(" 导入配置 | "),
            Span::styled("[t]", Style::default().fg(Color::Yellow)),
            Span::raw(" 测速 | "),
            Span::styled("[T]", Style::default().fg(Color::Yellow)),
            Span::raw(" TUN开关 | "),
            Span::styled("[r]", Style::default().fg(Color::Magenta)),
            Span::raw(" 重启 | "),
            Span::styled("[q]", Style::default().fg(Color::Red)),
            Span::raw(" 退出"),
        ])
    };

    let footer = Paragraph::new(content)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::DarkGray)),
        )
        .wrap(Wrap { trim: true });

    f.render_widget(footer, area);
}

fn draw_overview(f: &mut Frame, app: &App, area: Rect) {
    if !app.is_running {
        let text = vec![
            Line::from(Span::styled(
                "🔴 Mihomo 核心未在运行",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from("按 [6] 进入控制设置页面启动核心，或在终端运行 `mm start`。"),
        ];
        let p = Paragraph::new(text).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" 概览 "),
        );
        f.render_widget(p, area);
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(10), // Traffic Sparklines
            Constraint::Min(8),     // Cards (Resources & Network)
        ])
        .split(area);

    let chart_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    let up_rate = app.current_up_rate;
    let down_rate = app.current_down_rate;

    let up_sparkline = Sparkline::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(format!(" ⬆ 实时上传 ({}/s) ", format_bytes(up_rate)))
                .border_style(Style::default().fg(Color::Green)),
        )
        .data(&app.upload_history)
        .style(Style::default().fg(Color::Green));
    f.render_widget(up_sparkline, chart_chunks[0]);

    let down_sparkline = Sparkline::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(format!(" ⬇ 实时下载 ({}/s) ", format_bytes(down_rate)))
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .data(&app.download_history)
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(down_sparkline, chart_chunks[1]);

    let info_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    // System Info Card
    let sys_text = vec![
        Line::from(vec![
            Span::styled("• 物理内存占用:  ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{:.1} MB", app.memory_mb),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("• 活跃网络连接:  ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{} 个", app.connections.connections.len()),
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("• 累计上传流量:  ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format_bytes(app.connections.upload_total),
                Style::default().fg(Color::Green),
            ),
        ]),
        Line::from(vec![
            Span::styled("• 累计下载流量:  ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format_bytes(app.connections.download_total),
                Style::default().fg(Color::Cyan),
            ),
        ]),
    ];

    let sys_card = Paragraph::new(sys_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 📊 资源统计与连接 ")
            .border_style(Style::default().fg(Color::Yellow)),
    );
    f.render_widget(sys_card, info_chunks[0]);

    // Network Config Card
    let tun = app.configs.tun.as_ref();
    let tun_enable = tun.and_then(|t| t.enable).unwrap_or(false);
    let tun_dev = tun.and_then(|t| t.device.as_deref()).unwrap_or("utun");
    let mode = app.configs.mode.as_deref().unwrap_or("rule").to_uppercase();
    let mixed_port = app.configs.mixed_port.unwrap_or(7893);
    let http_port = app.configs.port.unwrap_or(7890);

    let active_cfg_name = std::path::Path::new(&app.active_config_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("clashVerge.yaml");

    let net_text = vec![
        Line::from(vec![
            Span::styled("• 当前配置文件:  ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("📁 {}", active_cfg_name),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("• 分流路由模式:  ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("{} (规则分流)", mode),
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("• TUN 虚拟网卡:  ", Style::default().add_modifier(Modifier::BOLD)),
            if tun_enable {
                Span::styled(
                    format!("🟢 开启 ({})", tun_dev),
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled("⚪️ 已关闭", Style::default().fg(Color::DarkGray))
            },
        ]),
        Line::from(vec![
            Span::styled("• 端口监听设置:  ", Style::default().add_modifier(Modifier::BOLD)),
            Span::styled(
                format!("Mixed: {} | HTTP: {}", mixed_port, http_port),
                Style::default().fg(Color::DarkGray),
            ),
        ]),
    ];

    let net_card = Paragraph::new(net_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 🛡️ 路由模式与配置 ")
            .border_style(Style::default().fg(Color::Cyan)),
    );
    f.render_widget(net_card, info_chunks[1]);
}

fn draw_proxies(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(32), Constraint::Min(0)])
        .split(area);

    let groups = app.get_sorted_groups();
    if groups.is_empty() {
        let p = Paragraph::new("正在加载策略组与节点数据...").block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" 策略与节点 "),
        );
        f.render_widget(p, area);
        return;
    }

    let current_group_idx = app.group_index.min(groups.len().saturating_sub(1));
    let current_group_name = &groups[current_group_idx];

    let group_items: Vec<ListItem> = groups
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let item = app.proxies.get(g);
            let now = item.and_then(|p| p.now.as_deref()).unwrap_or("");
            let style = if i == current_group_idx {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(format!(" {} ({})", g, now)).style(style)
        })
        .collect();

    let groups_list = List::new(group_items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" 📁 策略组列表 ")
            .border_style(Style::default().fg(Color::Cyan)),
    );
    f.render_widget(groups_list, chunks[0]);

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

    let node_items: Vec<ListItem> = nodes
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

            let is_selected_in_cursor = i == app.node_index;
            let is_active = node.as_str() == current_active_node;

            let marker = if is_active { "✓ " } else { "  " };

            let content = Line::from(vec![
                Span::styled(
                    marker,
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
                Span::raw(format!("{:<40}", node)),
                Span::styled(
                    format!("[{}]", delay_str),
                    Style::default()
                        .fg(delay_color)
                        .add_modifier(Modifier::BOLD),
                ),
            ]);

            let item_style = if is_selected_in_cursor {
                if is_active {
                    Style::default()
                        .fg(Color::White)
                        .bg(Color::Blue)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                }
            } else if is_active {
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            ListItem::new(content).style(item_style)
        })
        .collect();

    let right_title = format!(
        " 🚀 [{}] 节点列表 (当前: {}) [Enter切换 / t测速] ",
        current_group_name, current_active_node
    );
    let nodes_list = List::new(node_items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(right_title)
            .border_style(Style::default().fg(Color::Green)),
    );
    f.render_widget(nodes_list, chunks[1]);
}

fn draw_connections(f: &mut Frame, app: &App, area: Rect) {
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
        Cell::from("代理链走向"),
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
            let chains = c.chains.join(" -> ");

            let row = Row::new(vec![
                Cell::from(target),
                Cell::from(proc.to_string()),
                Cell::from(rule.to_string()),
                Cell::from(format_bytes(c.upload)),
                Cell::from(format_bytes(c.download)),
                Cell::from(chains),
            ]);

            if i == app.conn_index {
                row.style(
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                row
            }
        })
        .collect();

    let widths = [
        Constraint::Percentage(25),
        Constraint::Percentage(15),
        Constraint::Percentage(15),
        Constraint::Percentage(10),
        Constraint::Percentage(10),
        Constraint::Percentage(25),
    ];

    let title = format!(
        " 🔗 活跃网络连接 ({} 个) [按 d 切断选中 / 按 C 清空全部] ",
        conns.len()
    );
    let table = Table::new(rows, widths)
        .header(header)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(title)
                .border_style(Style::default().fg(Color::Cyan)),
        );

    f.render_widget(table, area);
}

fn draw_rules(f: &mut Frame, app: &App, area: Rect) {
    let rules = &app.rules;
    if rules.is_empty() {
        let p = Paragraph::new("正在加载分流规则...").block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .title(" 📜 分流规则 "),
        );
        f.render_widget(p, area);
        return;
    }

    let header = Row::new(vec![
        Cell::from("类型 (Type)"),
        Cell::from("匹配内容 (Payload)"),
        Cell::from("走向 (Proxy)"),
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
            if i == app.rule_index {
                row.style(
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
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
                .title(title)
                .border_style(Style::default().fg(Color::Cyan)),
        );

    f.render_widget(table, area);
}

fn draw_logs(f: &mut Frame, _app: &App, area: Rect) {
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
            .title(" 📑 实时核心运行日志 (/tmp/mihomo_run.log) ")
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    f.render_widget(p, area);
}

fn draw_config(f: &mut Frame, app: &App, area: Rect) {
    let tun_enable = app.configs.tun.as_ref().and_then(|t| t.enable).unwrap_or(false);
    let active_cfg_name = std::path::Path::new(&app.active_config_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("clashVerge.yaml");

    let items = vec![
        format!("📁 切换/热重载 YAML 配置文件 (当前: {})", active_cfg_name),
        "➕ 导入/添加新的本地 YAML 配置文件".to_string(),
        format!(
            "🛡️  TUN 模式: {}",
            if tun_enable {
                "🟢 开启 (全局虚拟网卡接管)"
            } else {
                "⚪️ 关闭"
            }
        ),
        "🎯 分流模式: 切换为 规则分流 (RULE)".to_string(),
        "🌍 分流模式: 切换为 全局代理 (GLOBAL)".to_string(),
        "⚡ 分流模式: 切换为 全局直连 (DIRECT)".to_string(),
        "🌐 macOS Wi-Fi 系统代理开关".to_string(),
        "🔄 重启核心 (Restart)".to_string(),
        if app.is_running {
            "🔴 停止 Mihomo 核心 (Stop)".to_string()
        } else {
            "🟢 启动 Mihomo 核心 (Start)".to_string()
        },
        "🧹 一键切断并清空所有活跃网络连接 (Flush)".to_string(),
        "🌐 打开 Web 控制面板 (MetaCubeXD)".to_string(),
    ];

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let style = if i == app.config_index {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(format!("  {}  ", item)).style(style)
        })
        .collect();

    let list = List::new(list_items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .title(" ⚙️ 核心设置与快捷控制 [Enter 切换/执行] ")
            .border_style(Style::default().fg(Color::Cyan)),
    );

    f.render_widget(list, area);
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

    // Option to add new YAML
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
            .title(" ➕ 导入/添加自定义 YAML 配置 ")
            .border_style(Style::default().fg(Color::Green)),
    );

    f.render_widget(p, area);
}

fn draw_startup_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 45, f.area());
    f.render_widget(Clear, area);

    let active_cfg_name = std::path::Path::new(&app.active_config_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("clashVerge.yaml");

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
