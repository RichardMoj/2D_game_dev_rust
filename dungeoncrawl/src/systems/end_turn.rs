use crate::prelude::*;

#[system]
#[read_component(Health)]
#[read_component(Player)]
#[read_component(Point)]
pub fn end_turn(#[resource] turn_state: &mut TurnState, ecs: &mut SubWorld) {
    // query for entities with health component, filter to only return those
    // with a player component
    let mut query = <(&Health, &Point)>::query().filter(component::<Player>());

    let mut amulet = <&Point>::query().filter(component::<AmuletOfYala>());

    let current_state = turn_state.clone();
    let mut new_state = match current_state {
        TurnState::AwaitingInput => return,
        TurnState::PlayerTurn => TurnState::MonsterTurn,
        TurnState::MonsterTurn => TurnState::AwaitingInput,
        _ => current_state,
    };

    let amulet_loc = amulet.iter(ecs).nth(0).unwrap();

    query.iter(ecs).for_each(|(hitpoints, pos)| {
        if hitpoints.current < 1 {
            new_state = TurnState::GameOver;
        }

        if pos == amulet_loc {
            new_state = TurnState::Victory;
        }
    });

    *turn_state = new_state;
}
