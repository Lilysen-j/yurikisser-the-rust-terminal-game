/// yurikisser-the-rust-terminal-game
use ::basicgame::*;
use random::{self, Default, Source};
use std::{
    self,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

const PLAYER: usize = 0;
static RANDOM: Default = random::default(SystemTime::now().duration_since(UNIX_EPOCH));
fn main() {
    /// a list of all effects currently in the game
    /// these are ment to be CLONED, use ```rust clone()```
    const EFFECT_DATABASE: [Effect; 1] = [Effect::new("Hug", 3)];

    /// a list of all effects currently in the game
    /// these are ment to be `CLONED`, use ```rust clone()```
    const MOVE_DATABASE: [Move; 1] = [Move::new("Hug", 0, -2, EFFECT_DATABASE[0])];

    let time: Duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time doesn't exist?? (please check your time crystal)");

    println!(
        "around {0} seconds from {1}...",
        random::default(time.as_secs()).read_u64(),
        "1970-01-01 00:00:00 UTC"
    );
    big_space();
    println!("WELCOME TO YURIKISSER");
    println!("Your goal is to kiss girls!!");
    let name = input("your name [;s --> ");
    let player: Girl = Girl::new(name, true, 10, 10, vec![], vec![MOVE_DATABASE[0]]);
    big_space();
    println!("here is one now!!");
    let alice: Girl = Girl::new(String::from("alice"), false, 7, 100, vec![], vec![]);
    alice.stats();
    big_space();
    alice.speak("im evil");
    println!("uh oh, she's a bit evil!! tho its finee you love her!");
    println!("anyway go battle for love and efffection!!!");
    let mut player_team: Vec<Girl> = vec![];
    let mut enemy_team: Vec<Girl> = vec![];
    enemy_team.push(alice);
    player_team.push(player);
    input("press enter to start");

    battle(&mut player_team, &mut enemy_team, true, &time);
}

/// buffer between messages, lasts two spaces
fn big_space() {
    println!("");
    println!("");
}

fn player_team_move_selection(polycule_mate: usize, player_team: &mut Vec<Girl>) -> i16 {
    let player_team_start_dialog: [&str; 6] = [
        "my turn!",
        "aaaawwwwww....",
        "FUCK!!",
        "ok!!",
        "hehe!",
        "i dont wanna.",
    ];
    player_team[polycule_mate].speak(player_team_start_dialog[RANDOM.read_u64() as usize]);
    player_team[polycule_mate].show_moves();
    let player_move: i16 = basicgame::input("choose a move (pick number): ")
        .parse()
        .unwrap();
    return player_move;
}

fn battle(
    player_team: &mut Vec<Girl>,
    enemy_team: &mut Vec<Girl>,
    clear_after_battle: bool,
    time: &Duration,
) {
    clear_screen();
    loop {
        let current_selected_player_move: i16 = player_team_move_selection(PLAYER, player_team);

        if enemy_team.iter().all(|f| f.alive != true) {
            println!("you won!!");

            break;
        }

        if player_team.iter().all(|f| f.alive != true) {
            println!("you lost!!");
            break;
        }
    }
    if clear_after_battle == true {
        enemy_team.clear();
    }
}

/// women, girl the main protagonists and players of the game, kissable, polyculable and otherwise structs for the world
/// they are the main friends and enemys of this program
struct Girl {
    /// name is a String
    name: String,
    /// are they(girl) part of YOUR team??
    part_of_polycule: bool,
    /// how much resistance do they(girl) have against joining
    resistance: i16,
    /// health of girl, if zero or lower (extra dead), they(girl) become dead
    health: i16,
    /// all girls are alive when creating them, as you can not make a dead girl spawn.
    /// this variable is for two things:
    /// 1. keeping track of which enemys are alive in a battles
    /// 2. keeping track of aliveness
    /// its so i dont have to check each and every girls hp
    alive: bool,
    /// current list effects on girl
    current_effects: Vec<Effect>,
    /// moves the girl has availible
    current_moves: Vec<Move>,
}

impl Girl {
    /// makes a new girl
    fn new(
        name: String,
        part_of_polycule: bool,
        resistance: i16,
        health: i16,
        current_effects: Vec<Effect>,
        current_moves: Vec<Move>,
    ) -> Self {
        Girl {
            name,
            part_of_polycule,
            resistance,
            alive: true,
            health,
            current_effects,
            current_moves,
        }
    }

    /// print all variables of the current girl on seperate lines
    fn stats(&self) {
        println!("{self}");
    }

    /// our resistance and death checker
    fn update(&mut self) {
        if self.resistance <= 0 {
            self.part_of_polycule = true;
        } else {
            self.part_of_polycule = false;
        }

        if self.health <= 0 {
            self.alive = false;
        } else {
            self.alive = true;
        }
    }
    /// show list of the currently availble moves on a girl
    fn show_moves(&self) {
        for (i, m) in self.current_moves.iter().enumerate() {
            println!("{0}: {1}", i, m.name)
        }
    }

    /// show list of curent effects on a girl
    fn show_effects(&self) {
        for (i, m) in self.current_effects.iter().enumerate() {
            println!("[ {0}: {1} ]", i, m.name)
        }
    }

    /// makes girl speak a line
    fn speak(&self, line: &str) {
        println!("{0}: {1}", self.name, line);
    }
}

/// an effect on a girl, can be various things
#[derive(Clone, Copy)]
struct Effect {
    name: &'static str,
    duration: u16,
}

impl Effect {
    const fn new(name: &'static str, duration: u16) -> Self {
        Effect { name, duration }
    }
}
/// a move is a action of some kind
/// it can damage
/// it can not
/// most moves cause an effect of some kind
#[derive(Clone, Copy)]
struct Move {
    /// name of move, is a string since you can't declare it dynamically
    name: &'static str,
    /// damage of move, removes health from girl
    damage: i16,
    /// change of resistance on move
    resistance_change: i16,
    /// causes an effect upon move
    cause_effect: Effect,
}

impl Move {
    const fn new(
        name: &'static str,
        damage: i16,
        resistance_change: i16,
        cause_effect: Effect,
    ) -> Self {
        Move {
            name,
            damage,
            resistance_change,
            cause_effect,
        }
    }

    /// do the move
    /// effects health, resistance and current effects based off move
    fn act_on_move(&mut self, target_girl: &mut Girl) {
        target_girl.health += self.damage;
        target_girl.resistance += self.resistance_change;
        target_girl.current_effects.push(self.cause_effect.clone());
    }
}

// im goNNa bust from all this women making

// display trait
impl std::fmt::Display for Effect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{0} {1}", self.name, self.duration)
    }
}

impl std::fmt::Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{0}, {1}, {2}, {3}",
            self.name, self.damage, self.resistance_change, self.cause_effect
        )
    }
}

impl std::fmt::Display for Girl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{0}, {1}", self.name, self.health)?;

        for (i, n) in self.current_effects.iter().enumerate() {
            write!(f, "{0}: {1} ", i, n)?;
        }

        for (i, n) in self.current_moves.iter().enumerate() {
            write!(f, "{0}: {1} ", i, n)?;
        }

        write!(f, "{0}, {1}", self.alive, self.part_of_polycule)?;

        Ok(())
    }
}
