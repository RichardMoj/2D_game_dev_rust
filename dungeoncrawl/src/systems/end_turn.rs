use crate::prelude::*;

#[system]
#[read_component(Health)]
#[read_component(Player)]
pub fn end_turn(#[resource] turn_state: &mut TurnState, ecs: &mut SubWorld) {
    // query for entities with health component, filter to only return those
    // with a player component
    let mut query = <&Health>::query().filter(component::<Player>());

    let current_state = turn_state.clone();
    let mut new_state = match current_state {
        TurnState::AwaitingInput => return,
        TurnState::PlayerTurn => TurnState::MonsterTurn,
        TurnState::MonsterTurn => TurnState::AwaitingInput,
        _ => current_state,
    };

    query.iter(ecs).for_each(|hitpoints| {
        if hitpoints.current < 1 {
            new_state = TurnState::GameOver;
        }
    });

    *turn_state = new_state;
}
