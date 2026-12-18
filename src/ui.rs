use crate::ghosts::Ghost;
use crate::maps::MAX_LEVEL;
use crate::player::Player;
use crate::renderer::{Color, Frame};
use crate::storage::SaveData;

pub const LEVELS_PER_PAGE: u8 = 5;

pub fn main_menu() -> Frame {
    let mut frame = Frame::new();

    frame.pushln("===============================", Color::Default, true);
    frame.pushln("           RUSTYMAN            ", Color::Orange, true);
    frame.pushln("===============================", Color::Default, true);

    frame.push("Press Enter To ", Color::Default, true);
    frame.pushln("Play", Color::Green, true);

    frame.push("Press Q To ", Color::Default, true);
    frame.pushln("Exit", Color::Red, true);

    frame.pushln("===============================", Color::Default, true);

    frame
}

pub fn menu() -> Frame {
    let mut frame = Frame::new();

    frame.pushln("===============================", Color::Default, true);
    frame.pushln("           RUSTYMAN            ", Color::Orange, true);
    frame.pushln("===============================", Color::Default, true);

    frame.push("Press Enter To ", Color::Default, true);
    frame.pushln("Resume", Color::Green, true);

    frame.push("Press E To ", Color::Default, true);
    frame.pushln("Select Level", Color::Yellow, true);

    frame.push("Press Q To ", Color::Default, true);
    frame.pushln("Exit", Color::Red, true);

    frame.pushln("===============================", Color::Default, true);

    frame
}

pub fn winning(win: bool, player: &Player, total_score: i32) -> Frame {
    let mut frame = Frame::new();
    frame.pushln("===============================", Color::Default, true);
    let win_massage: &str;

    if win {
        win_massage = "YOU WIN";
        frame.push(win_massage, Color::Yellow, true);
    } else {
        win_massage = "YOU lOSE";
        frame.push(win_massage, Color::Red, true);
    }
    frame.new_line();

    frame.pushln("===============================", Color::Default, true);

    frame.push("YOUR SCORE: ", Color::Default, true);
    frame.pushln(&player.score.to_string(), Color::Default, true);

    frame.push("TOTAL SCORE: ", Color::Default, true);
    frame.pushln(&total_score.to_string(), Color::Default, true);

    frame.pushln("===============================", Color::Default, true);

    if win {
        frame.push("Press Enter To ", Color::Default, true);
        frame.pushln("Contnue", Color::Green, true);
    } else {
        frame.push("Press Enter To ", Color::Default, true);
        frame.pushln("Retry", Color::Green, true);
    }

    frame.push("Press E To ", Color::Default, true);
    frame.pushln("Select Level", Color::Red, true);

    frame.push("Press Q To ", Color::Default, true);
    frame.pushln("Exit", Color::Red, true);

    frame.pushln("===============================", Color::Default, true);

    frame
}

pub fn level_continue(current_level: &u8) -> Frame {
    let mut frame = Frame::new();

    frame.pushln("===============================", Color::Default, true);
    frame.pushformat(
        format!("         Level {} Cleared \n", current_level),
        Color::Default,
        true,
    );
    frame.pushln("===============================", Color::Default, true);

    frame.push("Press Enter To ", Color::Default, true);
    frame.pushln("Continue", Color::Green, true);

    frame.push("Press E To ", Color::Default, true);
    frame.pushln("Select Level", Color::Yellow, true);

    frame.push("Press Q To ", Color::Default, true);
    frame.pushln("Exit", Color::Red, true);
    frame.pushln("===============================", Color::Default, true);

    frame
}

pub fn end(player: &Player, total_score: i32) -> Frame {
    let mut frame = Frame::new();
    frame.pushln("===============================", Color::Default, true);

    frame.pushln("The End", Color::Green, true);

    frame.pushln("===============================", Color::Default, true);

    frame.push("YOUR SCORE: ", Color::Default, true);
    frame.pushln(&player.score.to_string(), Color::Default, true);

    frame.push("TOTAL SCORE: ", Color::Default, true);
    frame.pushln(&total_score.to_string(), Color::Default, true);

    frame.pushln("===============================", Color::Default, true);

    frame.push("Press Enter To ", Color::Default, true);
    frame.pushln("Play again", Color::Green, true);

    frame.push("Press E To ", Color::Default, true);
    frame.pushln("Select Level", Color::Yellow, true);

    frame.push("Press Q To ", Color::Default, true);
    frame.pushln("Exit", Color::Red, true);
    frame.pushln("===============================", Color::Default, true);
    frame
}

pub fn header(current_level: &u8) -> Frame {
    let mut frame = Frame::new();

    frame.pushln("===============================", Color::Default, true);
    frame.pushformat(
        format!("          Level : {}  \n", current_level),
        Color::Default,
        true,
    );
    frame.pushln("===============================", Color::Default, true);

    frame
}

pub fn stats(player: &Player) -> Frame {
    let mut frame = Frame::new();
    frame.pushln("===============================", Color::Default, true);

    frame.push("SCORE: ", Color::Default, true);
    frame.push(&player.score.to_string(), Color::Default, true);

    frame.push("    LIVES: ", Color::Default, true);
    frame.pushln(&player.lives.to_string(), Color::Green, true);

    frame.push("Power : ", Color::Default, true);
    frame.pushln(&player.power_mode_duration.to_string(), Color::Yellow, true);
    frame.pushln("===============================", Color::Default, true);
    frame
}

pub fn ghost_detector(player: &Player, ghost: &Ghost) -> Frame {
    let mut frame = Frame::new();
    let dist: usize = ghost.pos_x.abs_diff(player.pos_x) + ghost.pos_y.abs_diff(player.pos_y);
    frame.pushln("Ghost Detector:     ", Color::Default, true);
    if dist <= 4 && ghost.live && !player.is_power_mode {
        frame.pushln("WARNING GHOST CLOSE DETECTED", Color::Red, true);
    } else if dist <= 6 && ghost.live && !player.is_power_mode {
        frame.pushln("WARNING GHOST GETTING CLOSE    ", Color::Yellow, true);
    } else {
        frame.pushln("OK                             ", Color::Green, true);
    }
    frame.pushln("===============================", Color::Default, true);
    frame
}

pub fn select_level(selected: u8, save: &SaveData) -> Frame {
    let page = (selected - 1) / LEVELS_PER_PAGE;
    let total_pages = MAX_LEVEL.div_ceil(LEVELS_PER_PAGE);

    let start = page * LEVELS_PER_PAGE + 1;
    let end = (start + LEVELS_PER_PAGE - 1).min(MAX_LEVEL);

    let mut frame = Frame::new();
    frame.pushln("==================================", Color::Default, true);
    frame.pushln("           LEVEL SELECT           ", Color::Default, true);
    frame.pushln("==================================", Color::Default, true);

    for level in start..=end {
        if level == selected {
            frame.push("> ", Color::Rust, true);
        } else {
            frame.push("  ", Color::Default, true);
        }
        frame.push(
            &format!("LEVEL {:<2} ----------  ", level),
            Color::Default,
            true,
        );

        if save.is_done(level) {
            frame.pushln("[  DONE  ]", Color::Green, true);
        } else if !save.is_unlocked(level) {
            frame.pushln("[ LOCKED ]", Color::Red, true);
        } else {
            frame.pushln("[UNLOCKED]", Color::Rust, true);
            // frame.new_line();
        }
    }

    frame.pushln("----------------------------------", Color::Default, true);
    frame.pushln("WASD: Move, Enter: Select, Q: Back", Color::Default, true);
    frame.pushln("==================================", Color::Default, true);
    frame.pushformat(
        format!("Page : {} / {} \n", (page + 1), total_pages),
        Color::Default,
        true,
    );

    frame
}
