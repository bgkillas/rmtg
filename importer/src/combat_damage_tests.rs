use crate::card::{KeyWord, Player, SubCard};
use crate::combat_damage::CombatData;
use enum_map::EnumMap;
use std::num::NonZero;
fn e(array: [u64; 4]) -> EnumMap<Player, u64> {
    EnumMap::<Player, _>::from_fn(|f| array.get(f.val() as usize).copied().unwrap_or_default())
}
#[test]
pub fn test_combat_damage() {
    let mut attacker = SubCard::default();
    attacker.controller = Player::Zero;
    attacker.attributes.power = Some(8u8.into());
    attacker.attributes.toughness = Some(8u8.into());
    let mut blocker1 = SubCard::default();
    blocker1.controller = Player::One;
    blocker1.attributes.power = Some(1u8.into());
    blocker1.attributes.toughness = Some(1u8.into());
    let mut blocker2 = SubCard::default();
    blocker2.controller = Player::Two;
    blocker2.attributes.power = Some(2u8.into());
    blocker2.attributes.toughness = Some(2u8.into());
    let mut blocker3 = SubCard::default();
    blocker3.controller = Player::Three;
    blocker3.attributes.power = Some(3u8.into());
    blocker3.attributes.toughness = Some(3u8.into());
    assert_eq!(
        CombatData::get(&attacker, &mut []),
        Some(CombatData::new(8, e([0, 0, 0, 0])))
    );
    *attacker.get_mut(KeyWord::Lifelink) = NonZero::new(1);
    assert_eq!(
        CombatData::get(&attacker, &mut []),
        Some(CombatData::new(8, e([8, 0, 0, 0])))
    );
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1]),
        Some(CombatData::new(0, e([8, 0, 0, 0])))
    );
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1, &blocker2, &blocker3]),
        Some(CombatData::new(0, e([8, 0, 0, 0])))
    );
    *attacker.get_mut(KeyWord::Trample) = NonZero::new(1);
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1]),
        Some(CombatData::new(7, e([8, 0, 0, 0])))
    );
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1, &blocker2, &blocker3]),
        Some(CombatData::new(2, e([8, 0, 0, 0])))
    );
    *attacker.get_mut(KeyWord::Deathtouch) = NonZero::new(1);
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1]),
        Some(CombatData::new(7, e([8, 0, 0, 0])))
    );
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1, &blocker2, &blocker3]),
        Some(CombatData::new(5, e([8, 0, 0, 0])))
    );
    *attacker.get_mut(KeyWord::DoubleStrike) = NonZero::new(1);
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1]),
        Some(CombatData::new(15, e([16, 0, 0, 0])))
    );
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1, &blocker2, &blocker3]),
        Some(CombatData::new(13, e([16, 0, 0, 0])))
    );
    *blocker2.get_mut(KeyWord::Indestructible) = NonZero::new(1);
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1, &blocker2, &blocker3]),
        Some(CombatData::new(12, e([16, 0, 0, 0])))
    );
    *blocker3.get_mut(KeyWord::Deathtouch) = NonZero::new(1);
    *blocker3.get_mut(KeyWord::FirstStrike) = NonZero::new(1);
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1, &blocker2, &blocker3]),
        Some(CombatData::new(5, e([8, 0, 0, 0])))
    );
    *attacker.get_mut(KeyWord::Indestructible) = NonZero::new(1);
    assert_eq!(
        CombatData::get(&attacker, &mut [&blocker1, &blocker2, &blocker3]),
        Some(CombatData::new(12, e([16, 0, 0, 0])))
    );
}
