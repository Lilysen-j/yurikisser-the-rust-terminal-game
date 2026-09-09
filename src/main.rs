/// yurikisser-the-rust-terminal-game
use ::basicgame::*;
use core::num;
use random::{self, Default, Source};
use std::{
    self,
    time::{Duration, SystemTime, UNIX_EPOCH},
    usize,
};

const PLAYER: usize = 0;

///**WARNING: THISS IS NOT GAME SAVE DATA, THIS IS DATA REQUIRED FOR THE GAME**
/// Game based stuff, basically stuff for the game
/// contrains random and seed
/// please pass this around to various functions
///
/// example on how to make new game
/// ``` rust
/// // random seed based off time, used for random
/// let seed: u64 = SystemTime::now()
///     .duration_since(UNIX_EPOCH)
///     .unwrap()
///     .as_secs();

/// // random, allows randomness
/// let random: Default = random::default(seed);

/// let time: Duration = SystemTime::now()
///     .duration_since(UNIX_EPOCH)
///    .expect("time doesn't exist?? (please check your time crystal)");

/// /// a list of all effects currently in the game
/// /// these are ment to be CLONED, use ```rust clone()```

/// const EFFECT_DATABASE: [Effect; 1] = [Effect::new("Hug", 3)];

/// /// a list of all effects currently in the game
//// /// these are ment to be `CLONED`, use ```rust clone()```
/// const MOVE_DATABASE: [Move; 1] = [Move::new("Hug", 0, -2, EFFECT_DATABASE[0])];

/// let mut game_data: GameData = GameData::new(seed, random,time, EFFECT_DATABASE, MOVE_DATABASE, ...);

/// ```
struct GameData {
    seed: u64,
    random: Default,
    time: Duration,
    effect_database: [Effect; 1],
    move_database: [Move; 1],
}

impl GameData {
    fn new(
        seed: u64,
        random: Default,
        time: Duration,
        effect_database: [Effect; 1],
        move_database: [Move; 1],
    ) -> Self {
        Self {
            seed,
            random,
            time,
            effect_database,
            move_database,
        }
    }
}

// the playable game experiance ------------------------------------------------

fn main() {
    let time: Duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time doesn't exist?? (please check your time crystal)");

    // random seed based off time, used for random
    let seed: u64 = time.as_secs();

    // random, allows randomness
    let random: Default = random::default(seed);

    /// a list of all effects currently in the game
    /// these are ment to be CLONED, use ```rust clone()```

    static EFFECT_DATABASE: [Effect; 1] = [Effect::new("Hug", 3)];

    /// a list of all effects currently in the game
    /// these are ment to be `CLONED`, use ```rust clone()```
    static MOVE_DATABASE: [Move; 1] = [Move::new("Hug", 0, -2, EFFECT_DATABASE[0])];

    let mut game_data: GameData = GameData::new(seed, random, time, EFFECT_DATABASE, MOVE_DATABASE);

    println!(
        "around {0} seconds from {1}...",
        game_data.time.as_secs(),
        "1970-01-01 00:00:00 UTC"
    );
    big_space();
    println!("WELCOME TO YURIKISSER");
    println!("Your goal is to kiss girls!!");
    let name = input("your name [;s --> ");
    let player: Girl = Girl::new(name, true, 10, 10, vec![], vec![MOVE_DATABASE[0]]);
    big_space();
    println!("ok so your name is {0}, great. OH HEY HERE-", player.name);
    println!("here is one now!!");
    let alice: Girl = Girl::new(
        String::from("alice"),
        false,
        7,
        100,
        vec![],
        vec![MOVE_DATABASE[0]],
    );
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

    battle(&mut player_team, &mut enemy_team, true, &mut game_data);
}

/// buffer between messages, lasts two spaces
fn big_space() {
    println!("");
    println!("");
}

/// begin a battle!!
/// needs a lot of variables.
/// ```rust clear_after_battle``` means "go clear enemy team if they lose"
/// this allows for things like bosses or reaccuring villans without remaking the team
fn battle(
    player_team: &mut Vec<Girl>,
    enemy_team: &mut Vec<Girl>,
    clear_after_battle: bool,
    game_data: &mut GameData,
) {
    // is it the player turn
    let mut player_turn: bool = false;
    // is it the enemy's turn
    let mut enemy_turn: bool = true;
    // number of turns the battle takese
    let mut turn_number: i16 = 0;
    // what teammate of the player's "team" is currently active
    let mut player_team_active: usize = PLAYER;
    // what teammate of the player's team is currently active
    let mut enemy_team_active: usize = 0;
    clear_screen();

    println!("BATTLE  START!!");
    // ok so short explination of what going on here for my little stupid dummy scatter brain
    // tihs loop vvv tihs one rihgt here
    // is the battle loop, its what contains and holds all the battles, and also is the "game"
    // sort of. every turn is a turn, that is not turn deprendant, then player turn and enemy turn alternate
    // if player turn is true, player stuff happens
    // if enemy turn is true, eneemy stuff happens
    // loop ends when break happens of either enemy's are dead OR you convert them all to your polycule
    //
    loop {
        println!("its turn {0}", turn_number);

        if player_turn == true {
            println!("enemy turn!!");
            enemy_turn = true;
            player_turn = false;
        } else if enemy_turn == true {
            println!("player turn!!");
            player_turn = true;
            enemy_turn = false;
        }
        if enemy_team_active >= enemy_team.len() {
            enemy_team_active = 0;
        }

        if player_team_active >= player_team.len() {
            player_team_active = 0;
        }
        if player_turn == true {
            let current_selected_player_move: usize =
                player_team_move_selection(game_data, player_team_active, player_team);
            enemy_team_girl_list(enemy_team);
            let current_enemy_girl: usize = player_enemy_target_selection();
            // this just acts on a move YOU selected.
            // from what i know about my game, you can spiff it by just like, picking a number not assinged to any move
            player_team[player_team_active].current_moves[current_selected_player_move]
                .act_on_move(&mut enemy_team[current_enemy_girl]);
            player_team[player_team_active].current_moves[current_selected_player_move]
                .move_impact(&mut enemy_team[current_enemy_girl]);
            player_team_active += 1;
        } else if enemy_turn == true {
            // ok so the enemy must do stuff
            // do i want the enemy to go like pong where its like bouncy or whatever player turn
            // then enemy turn 1, then player, then enemy pretty much with enemys and player team on their own selection timer??
            // yea
            let current_selected_enemy_move: usize =
                enemy_team_move_selection(game_data, enemy_team_active, enemy_team);
            let current_player_girl: usize = enemy_player_target_selection(game_data, player_team);
            player_team_girl_list(player_team);
            enemy_team[enemy_team_active].current_moves[current_selected_enemy_move]
                .act_on_move(&mut player_team[current_player_girl]);
            enemy_team[enemy_team_active].current_moves[current_selected_enemy_move]
                .move_impact(&mut player_team[current_player_girl]);

            enemy_team_active += 1;
        }

        for f in player_team.iter_mut() {
            f.update();
        }
        for g in enemy_team.iter_mut() {
            g.update();
        }

        let player_lost = player_team.iter().all(|f| !f.alive || !f.part_of_polycule);
        let enemy_lost = enemy_team.iter().all(|f| !f.alive || f.part_of_polycule);

        if player_lost {
            println!("you won!!");
            break;
        }

        if enemy_lost {
            println!("you lost!!");
            break;
        }

        input("turn {1} end, progress to next? (press any to continue): ");
        turn_number += 1;
        clear_screen();
    }
    if clear_after_battle == true {
        enemy_team.clear();
    }
}

/// player (YOU THE USER) select move, gives usize
fn player_team_move_selection(
    game_data: &mut GameData,
    polycule_mate: usize,
    player_team: &mut Vec<Girl>,
) -> usize {
    let player_team_start_dialog: [&str; 6] = [
        "my turn!",
        "aaaawwwwww....",
        "FUCK!!",
        "ok!!",
        "hehe!",
        "i dont wanna.",
    ];
    let dialog_selection = game_data.random.read_u64() as usize % player_team_start_dialog.len();
    player_team[polycule_mate].speak(player_team_start_dialog[dialog_selection]);
    player_team[polycule_mate].show_moves();
    let player_move: usize =
        match basicgame::input("choose a girl to target your attack (pick number): ")
            .parse::<usize>()
        {
            Ok(num) => num,
            Err(_) => {
                println!("expected a number!");
                return 0;
            }
        };

    return player_move;
}

/// list the currently **alive** girls on the enemy team
fn enemy_team_girl_list(enemy_team: &mut Vec<Girl>) {
    println!("enemy team list");
    let mut iter: i16 = 0;
    for e in enemy_team {
        if e.alive == true {
            println!("{0}, {1}, {2} ", iter, e.alive, e.name);
        }
        iter += 1;
    }
}
/// a mirror of ```rust enemy_team_girl_list() ```, since that was made first
/// list the currently **alive** girls on the player team
fn player_team_girl_list(player_team: &mut Vec<Girl>) {
    println!("player team list");
    let mut iter: i16 = 0;
    for p in player_team {
        if p.alive == true {
            println!("{0}, {1}, {2} ", iter, p.alive, p.name);
        }
        iter += 1;
    }
}
/// choose a number to attack a enemy girl
/// **this is decoupled from ```enemy_team_girl_list()``` for some reason?
fn player_enemy_target_selection() -> usize {
    let player_move: usize =
        match basicgame::input("choose a girl to target your attack (pick number): ")
            .parse::<usize>()
        {
            Ok(num) => num,
            Err(_) => {
                println!("expected a number!");
                return 0;
            }
        };
    player_move
}

// this is used by ai (or the enemy) to select their target
fn enemy_player_target_selection(game_data: &mut GameData, player_team: &mut Vec<Girl>) -> usize {
    let enemy_target: usize = game_data.random.read_u64() as usize % player_team.len();

    enemy_target
}

// this is used by ai (or the enemy) to select their moves
fn enemy_team_move_selection(
    game_data: &mut GameData,
    enemy_girl: usize,
    enemy_team: &mut Vec<Girl>,
) -> usize {
    let enemy_choice: usize =
        game_data.random.read_u64() as usize % enemy_team[enemy_girl].current_moves.len();
    enemy_choice
}

// data -------------------------------------------------------------------------

/// women, girl the main protagonists and players of the game, kissable, polyculable and otherwise structs for the world
/// they are the main friends and enemys of this program
#[derive(Clone)]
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
    fn act_on_move(&self, target_girl: &mut Girl) {
        target_girl.health += self.damage;
        target_girl.resistance += self.resistance_change;
        target_girl.current_effects.push(self.cause_effect.clone());
    }

    /// this function is like when a move is acted apon but doesnt actually do the effects
    /// it also does the printing of stuff related to it
    /// like damage numbers and like ... other stuff
    /// the reaction OOHHH BIG HILL
    fn move_impact(&self, target_girl: &mut Girl) {
        // hp
        print!(
            "hp: {0} -> {1}",
            target_girl.health,
            target_girl.health + self.damage
        );
        if target_girl.health + self.damage < target_girl.health / 5 {
            print!("CRIT!! by {0}", target_girl.health - self.damage);
        }
        println!("");
        // resistance
        print!(
            "resistance: {0} -> {1}",
            target_girl.resistance,
            target_girl.resistance + self.resistance_change
        );
        if target_girl.resistance + self.resistance_change < target_girl.resistance / 5 {
            print!(
                "CRIT!! by {0}",
                target_girl.resistance - self.resistance_change
            );
        }
        println!("");
        if target_girl.resistance <= 0 {
            print!("{0} is now loves you", target_girl.name);
        }
        println!("");
    }
}

// im goNNa bust from all this women making
// like i got other projecys and also schoolwork to do??
// lilly gonna actually really fucking bust from making girls all day and night
// ... how have i not worked on anyother projects than this for like the past month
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
