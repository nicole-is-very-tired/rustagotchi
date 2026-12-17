
pub struct App {
    pub selected_action: usize,
    pub message: String,
    pub actions: Vec<&'static str>,
}

impl App {
    pub fn new() -> Self {
        Self {
            selected_action: 0,
            message: String::from("Hello, human! I'm Miso!"),
            actions: vec![
                "Feed",
                "Clean",
                "Play",
                "Sleep",
            ],
        }
    }

    pub fn next_action(&mut self) {
        self.selected_action =
            (self.selected_action + 1) % self.actions.len();
    }

    pub fn previous_action(&mut self) {
        self.selected_action =
            (self.selected_action + self.actions.len() - 1)
                % self.actions.len();
    }

    pub fn select_action(&mut self) {
        self.message = match self.selected_action {
            0 => "Miso wants some delicious food!".to_string(),
            1 => "Miso is getting squeaky clean!".to_string(),
            2 => "Miso is having fun!".to_string(),
            3 => "Zzz... Miso is sleeping.".to_string(),
            _ => String::from("Miso is confused."),
        };
    }
}

