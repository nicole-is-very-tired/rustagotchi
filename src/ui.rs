
use ratatui::{
    layout::{Constraint, Direction, Layout, Alignment},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Gauge, Paragraph, Wrap},
    Frame,
};

use crate::app::App;

pub fn render(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(3),
            Constraint::Length(7),
            Constraint::Length(3),
        ])
        .split(frame.area());

    // Header
    let header = Paragraph::new("R U S T A G O T C H I")
        .style(
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(header, chunks[0]);

    // Pet
    let pet = Paragraph::new(
        r#"
          /\_/\
         ( o.o )
          > ^ <

           MISO
       A little sleepy
        "#
    )
    .alignment(Alignment::Center)
    .block(
        Block::default()
            .title(" YOUR PET ")
            .borders(Borders::ALL),
    );

    frame.render_widget(pet, chunks[1]);

    // Status
    let status = Paragraph::new(
        "Happiness   85/100\nHunger      25/100\nCleanliness 95/100\nEnergy      70/100"
    )
    .block(
        Block::default()
            .title(" STATUS ")
            .borders(Borders::ALL),
    );

    frame.render_widget(status, chunks[2]);

    // Actions
    let action_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .split(chunks[3]);

    for (index, action) in app.actions.iter().enumerate() {
        let selected = index == app.selected_action;

        let style = if selected {
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };

        let item = Paragraph::new(*action)
            .style(style)
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL));

        frame.render_widget(item, action_chunks[index]);
    }

    // Message
    let message = Paragraph::new(app.message.as_str())
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true })
        .block(
            Block::default()
                .title(" MISO SAYS ")
                .borders(Borders::ALL),
        );

    frame.render_widget(message, chunks[4]);
}

