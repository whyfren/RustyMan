use crate::ghosts::GhostType::Chaser;
use crate::ghosts::{Direction, Ghost};
use crate::maps::{MAX_LEVEL, MapGrid, get_map, is_win, render_map};
use crate::player::Player;
use crate::renderer::Frame;
use crate::storage::SaveData;
use crate::ui::{
    end, ghost_detector, header, level_continue, main_menu, menu, select_level, stats, winning,
};

#[derive(PartialEq, Clone, Copy)]
pub enum GameState {
    MainMenu,
    Menu,
    Playing,
    LevelWin,
    LevelSelect,
    GameOver,
    TheEnd,
}

pub struct Game {
    pacman: Player,
    ghost: Ghost,
    current_map: MapGrid,
    selected_level: u8,
    total_score: i32,
    last_move: char,

    pub state: GameState,
    pub should_quit: bool,

    pub save: SaveData,
}

impl Game {
    pub fn new() -> Game {
        let pacman = Player {
            // icon: 'C',
            pos_x: 7,
            pos_y: 7,
            lives: 3,
            score: 0,
            is_power_mode: false,
            power_mode_duration: 0,
            last_move: ' ',
        };

        // ghost declaration
        let ghost: Ghost = Ghost {
            // icon: 'G',
            pos_x: 7,
            pos_y: 5,
            live: true,
            last_dir: Direction::Up,
            ghost_type: Chaser,
            respawn_timer: 0,
        };

        let current_level: u8 = 1;
        let current_map: MapGrid = get_map(current_level);

        return Game {
            pacman,
            ghost,
            current_map,
            selected_level: 1,
            total_score: 0,
            last_move: ' ',
            state: GameState::MainMenu,
            should_quit: false,

            save: SaveData::new(),
        };
    }

    pub fn start_level(&mut self, level: u8) {
        self.state = GameState::Playing;
        self.save.current_level = level;
        self.selected_level = level;
        self.current_map = get_map(level);
        self.last_move = ' ';
        self.pacman.pos_x = 7;
        self.pacman.pos_y = 7;
        self.pacman.last_move = ' ';
        self.pacman.lives = 3;
        self.pacman.power_mode_duration = 0;
        self.pacman.is_power_mode = false;
        self.ghost.pos_x = 7;
        self.ghost.pos_y = 5;
        self.ghost.live = true;
        self.ghost.respawn_timer = 0;
        self.ghost.last_dir = Direction::Up;
        self.pacman.score = 0;
    }

    pub fn handle_input(&mut self, key: &str) {
        match self.state {
            GameState::MainMenu => {
                if key == "Enter" {
                    self.state = GameState::LevelSelect;
                    self.selected_level = self.save.current_level;
                }
                if key == "q" {
                    self.should_quit = true;
                } else {
                }
            }
            GameState::Menu => match key {
                "e" => {
                    self.state = GameState::LevelSelect;
                    self.selected_level = self.save.current_level;
                }
                "Enter" => self.state = GameState::Playing,
                "q" => self.state = GameState::MainMenu,
                _ => {}
            },
            GameState::Playing => match key {
                "w" => self.last_move = 'w',
                "a" => self.last_move = 'a',
                "s" => self.last_move = 's',
                "d" => self.last_move = 'd',
                "q" => self.state = GameState::Menu,
                _ => {}
            },
            GameState::LevelWin => match key {
                "Enter" => {
                    self.start_level(self.selected_level + 1);
                }
                "e" => {
                    self.state = GameState::LevelSelect;
                    self.selected_level = self.save.current_level;
                }
                "q" => {
                    self.state = GameState::MainMenu;
                }
                _ => {}
            },
            GameState::LevelSelect => match key {
                "w" => self.selected_level = self.selected_level.saturating_sub(1).max(1),
                "a" => self.selected_level = self.selected_level.saturating_sub(5).max(1),
                "s" => self.selected_level = self.selected_level.saturating_add(1).min(MAX_LEVEL),
                "d" => self.selected_level = self.selected_level.saturating_add(5).min(MAX_LEVEL),
                "Enter" => {
                    if self.save.is_unlocked(self.selected_level) {
                        self.start_level(self.selected_level);
                    }
                }
                "q" => self.state = GameState::MainMenu,
                _ => {}
            },
            GameState::GameOver => match key {
                "e" => {
                    self.state = GameState::LevelSelect;
                    self.selected_level = self.save.current_level;
                }
                "Enter" => {
                    self.start_level(self.selected_level);
                }
                "q" => self.state = GameState::MainMenu,
                _ => {}
            },
            GameState::TheEnd => match key {
                "e" => {
                    self.state = GameState::LevelSelect;
                    self.selected_level = self.save.current_level;
                }
                "Enter" => {
                    self.start_level(1);
                }
                "q" => self.state = GameState::MainMenu,
                _ => {}
            },
        }
    }

    pub fn tick(&mut self) {
        if self.state != GameState::Playing {
            return;
        }
        // player movement
        if self.last_move != ' ' {
            self.pacman.movement(self.last_move, &self.current_map);
        }
        // player mobement/

        // check pwer pallete
        self.pacman.check_power_pellet(&self.current_map);

        // eating the dot
        self.current_map[self.pacman.pos_y][self.pacman.pos_x] = ' ';

        // checking ghost collision
        self.pacman.check_ghost_collision(&mut self.ghost);

        // ghost movement
        if self.ghost.live {
            self.ghost.movement(&self.current_map, &mut self.pacman);
        } else if self.ghost.respawn_timer > 0 {
            self.ghost.respawn_timer -= 1;
        } else {
            self.ghost.pos_x = 7;
            self.ghost.pos_y = 5;
            self.ghost.live = true;
        }

        // checking ghost collision (again)
        self.pacman.check_ghost_collision(&mut self.ghost);

        if is_win(&self.current_map) {
            self.total_score += self.pacman.score;
            self.save.mark_done(self.selected_level);

            if self.selected_level == MAX_LEVEL {
                self.state = GameState::TheEnd;
            } else {
                self.state = GameState::LevelWin;
            }
            return;
        }

        if self.pacman.lives == 0 {
            self.total_score += self.pacman.score;
            self.state = GameState::GameOver;
        }
    }

    pub fn render(&self) -> Frame {
        let mut frame = Frame::new();
        match self.state {
            GameState::MainMenu => frame = main_menu(),

            GameState::Menu => frame = menu(),

            GameState::Playing => {
                frame.append(header(&self.selected_level));
                frame.append(render_map(&self.current_map, &self.pacman, &self.ghost));
                frame.append(stats(&self.pacman));
                frame.append(ghost_detector(&self.pacman, &self.ghost));
            }
            GameState::GameOver => frame = winning(false, &self.pacman, self.total_score),

            GameState::LevelWin => frame = level_continue(&self.selected_level),

            GameState::LevelSelect => frame = select_level(self.selected_level, &self.save),

            GameState::TheEnd => frame = end(&self.pacman, self.total_score),
        }

        frame
    }
}
