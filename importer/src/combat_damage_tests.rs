use crate::card::{CardAttributes, KeyWord, Player, SubCard};
use crate::combat_damage::CombatData;
use enum_map::EnumMap;
use std::num::NonZero;
fn e(array: [u64; 4]) -> EnumMap<Player, u64> {
    EnumMap::<Player, _>::from_fn(|f| array.get(f.val() as usize).copied().unwrap_or_default())
}
#[test]
pub fn test_combat_damage() {
    let mut attacker = SubCard {
        controller: Player::Zero,
        attributes: CardAttributes {
            power: Some(8u8.into()),
            toughness: Some(8u8.into()),
            ..CardAttributes::default()
        },
        ..SubCard::default()
    };
    let blocker1 = SubCard {
        controller: Player::One,
        attributes: CardAttributes {
            power: Some(1u8.into()),
            toughness: Some(1u8.into()),
            ..CardAttributes::default()
        },
        ..SubCard::default()
    };
    let mut blocker2 = SubCard {
        controller: Player::Two,
        attributes: CardAttributes {
            power: Some(2u8.into()),
            toughness: Some(2u8.into()),
            ..CardAttributes::default()
        },
        ..SubCard::default()
    };
    let mut blocker3 = SubCard {
        controller: Player::Three,
        attributes: CardAttributes {
            power: Some(3u8.into()),
            toughness: Some(3u8.into()),
            ..CardAttributes::default()
        },
        ..SubCard::default()
    };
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
