use crate::card_cache::CardCache;
use crate::coder::{DataCoder, DataCoderBox};
use crate::scryfall::{CACHE, Quality};
use bevy::asset::{Handle, StrongHandle};
use bevy::image::Image;
use bevy::log::warn;
use bevy::pbr::StandardMaterial;
use bevy::prelude::Component;
use bevy::ui::widget::ImageNode;
use bitcode::{Decode, Encode};
use enum_map::{Enum, EnumMap};
use enumset::{EnumSet, EnumSetType};
use nonmax::{NonMaxI32, NonMaxU32};
use rand::prelude::StdRng;
use rand::{Rng as _, make_rng};
use std::cmp::Ordering;
use std::fmt::{Debug, Display, Formatter};
use std::mem;
use std::num::NonZero;
use std::ops::{Deref, DerefMut};
use std::slice::{Iter, IterMut};
use std::str::FromStr;
use std::sync::Arc;
use uuid::Uuid;
rules::generate_types!();
#[derive(Debug, Default, Encode, Decode)]
pub struct CardId {
    pub subcard: SubCardId,
    pub attributes: CardAttributes,
}
#[derive(Debug, Default, Encode, Decode)]
pub struct SubCardId {
    #[bitcode(with = "DataCoder<Uuid>")]
    pub id: Uuid,
    pub global_id: u64,
}
#[derive(Debug, Default, Encode, Decode, Clone)]
pub struct Card {
    pub subcard: SubCard,
    pub equiped: Vec<SubCard>,
}
#[derive(Debug, Default, Encode, Decode, Clone)]
pub struct CardAttributes {
    pub transformed: bool,
    pub amount: Option<NonZero<u32>>,
    #[bitcode(with = "DataCoder<Option<NonMaxI32>>")]
    pub power: Option<NonMaxI32>,
    #[bitcode(with = "DataCoder<Option<NonMaxI32>>")]
    pub toughness: Option<NonMaxI32>,
    pub plus_one_counters: Option<NonZero<i32>>,
    #[bitcode(with = "DataCoder<Option<NonMaxU32>>")]
    pub loyalty: Option<NonMaxU32>,
    #[bitcode(with = "DataCoder<Option<NonMaxU32>>")]
    pub defense: Option<NonMaxU32>,
    #[bitcode(with = "DataCoder<Option<NonMaxU32>>")]
    pub misc: Option<NonMaxU32>,
    #[bitcode(with = "DataCoder<EnumMap<Counter, Option<NonZero<u32>>>>")]
    pub counters: EnumMap<Counter, Option<NonZero<u32>>>,
    pub is_token: bool,
    pub face_down: bool,
}
#[derive(Debug, Default, Encode, Decode, Clone, Copy)]
pub enum Commander {
    #[default]
    Not,
    First,
    Second,
}
#[derive(EnumSetType, Enum, Debug, Default, Encode, Decode, Hash, Component)]
pub enum Player {
    #[default]
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Spectator = 254,
    None = 255,
}
impl Player {
    pub fn val(self) -> u8 {
        match self {
            Self::Zero => 0,
            Self::One => 1,
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
            Self::Five => 5,
            Self::Six => 6,
            Self::Seven => 7,
            Self::Spectator => u8::MAX - 1,
            Self::None => u8::MAX,
        }
    }
    pub fn new(n: usize) -> Self {
        match n {
            0 => Self::Zero,
            1 => Self::One,
            2 => Self::Two,
            3 => Self::Three,
            4 => Self::Four,
            5 => Self::Five,
            6 => Self::Six,
            7 => Self::Seven,
            254 => Self::Spectator,
            255 => Self::None,
            _ => unreachable!(),
        }
    }
    pub fn iter() -> impl Iterator<Item = Self> {
        (0..8).map(Self::new)
    }
}
#[derive(Debug, Default, Encode, Decode)]
pub struct SubCard {
    pub inner: SubCardInner,
    pub global_id: u64,
    pub commander: Commander,
    pub owner: Player,
    pub controller: Player,
    pub attributes: CardAttributes,
}
#[derive(Debug, Default, Encode, Decode, Clone)]
pub struct SubCardInner {
    pub data: Arc<CardData>,
    pub quality: Quality,
    #[bitcode(with = "MaybeHandlesEncoded")]
    pub face_handles: MaybeHandles,
    #[bitcode(with = "MaybeHandlesEncoded")]
    pub back_handles: MaybeHandles,
}
#[derive(Hash, Eq, PartialEq, Debug, Clone, Default, Encode, Decode, Ord, PartialOrd)]
pub struct SetCn {
    pub set: Box<str>,
    pub cn: Box<str>,
}
#[derive(PartialEq, Debug, Clone, Default, Encode, Decode)]
pub struct CardData {
    #[bitcode(with = "DataCoder<Uuid>")]
    pub id: Uuid,
    pub set_cn: SetCn,
    #[bitcode(with = "DataCoderBox<Uuid>")]
    pub tokens: Box<[Uuid]>,
    pub front: CardInfo,
    pub back: Option<Box<CardInfo>>,
    pub transformable: bool,
}
#[derive(PartialEq, Debug, Default, Clone, Copy, Encode, Decode)]
pub enum Layout {
    #[default]
    Normal,
    Flip,
    Side,
}
#[derive(PartialEq, Default, Clone, Copy, Encode, Decode)]
pub struct Cost {
    pub has_cost: bool,
    pub white: u8,
    pub blue: u8,
    pub black: u8,
    pub red: u8,
    pub green: u8,
    pub snow: u8,
    pub colorless: u8,
    pub any: u8,
    pub pay: u8,
    pub var: u8,
    pub hybrid: u8,
}
#[derive(PartialEq, Debug, Clone, Default, Encode, Decode)]
pub struct CardInfo {
    #[bitcode(with = "DataCoder<Uuid>")]
    pub oracle_id: Uuid,
    pub name: Box<str>,
    pub mana_cost: Cost,
    pub type_line: Types,
    pub oracle_text: Box<str>,
    #[bitcode(with = "DataCoder<EnumSet<KeyWord>>")]
    pub keywords: EnumSet<KeyWord>,
    pub colors: Colors,
    pub color_identity: Colors,
    pub power: Option<i8>,
    pub toughness: Option<i8>,
    pub loyalty: Option<u8>,
    pub defense: Option<u8>,
    pub layout: Layout,
    pub has_unique_face: bool,
}
#[derive(Default, Debug, Clone)]
pub enum MaybeHandles {
    Some(Handles),
    Waiting,
    Downloading,
    #[default]
    None,
}
#[derive(Debug, Clone)]
pub struct Handles {
    pub image: Arc<StrongHandle>,
    pub material: Arc<StrongHandle>,
}
#[derive(Encode, Decode)]
enum MaybeHandlesEncoded {
    Waiting,
    None,
}
impl From<&MaybeHandles> for MaybeHandlesEncoded {
    fn from(value: &MaybeHandles) -> Self {
        match value {
            MaybeHandles::Some(_) | MaybeHandles::Waiting | MaybeHandles::Downloading => {
                Self::Waiting
            }
            MaybeHandles::None => Self::None,
        }
    }
}
impl From<MaybeHandlesEncoded> for MaybeHandles {
    fn from(value: MaybeHandlesEncoded) -> Self {
        match value {
            MaybeHandlesEncoded::Waiting => Self::Waiting,
            MaybeHandlesEncoded::None => Self::None,
        }
    }
}
#[derive(Default, Clone, PartialOrd, Encode, Decode, Eq, PartialEq)]
pub struct Types {
    pub super_type: SuperTypes,
    pub main_type: MainTypes,
    pub sub_type: SubTypes,
}
#[derive(Debug, Default, Clone, PartialOrd, Encode, Decode, Eq, PartialEq)]
pub struct SuperTypes {
    #[bitcode(with = "DataCoder<EnumSet<SuperType>>")]
    pub types: EnumSet<SuperType>,
}
#[derive(Debug, Default, Clone, PartialOrd, Encode, Decode, Eq, PartialEq)]
pub struct MainTypes {
    #[bitcode(with = "DataCoder<EnumSet<MainType>>")]
    pub types: EnumSet<MainType>,
}
#[derive(Debug, Default, Clone, PartialOrd, Encode, Decode, Eq, PartialEq)]
pub struct SubTypes {
    #[bitcode(with = "DataCoder<EnumSet<SubType>>")]
    pub types: EnumSet<SubType>,
}
#[derive(Default, Clone, Copy, Encode, Decode, PartialEq)]
pub struct Colors {
    #[bitcode(with = "DataCoder<EnumSet<Color>>")]
    pub colors: EnumSet<Color>,
}
#[derive(PartialOrd, Debug, Encode, Decode, EnumSetType)]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}
pub struct CardIter<'a> {
    pub subcard: &'a SubCard,
    pub equiped: Iter<'a, SubCard>,
    pub started: bool,
}
pub struct CardIterMut<'a> {
    pub subcard: *mut SubCard,
    pub equiped: IterMut<'a, SubCard>,
    pub started: bool,
}
#[derive(Debug)]
pub enum Order {
    Greater,
    Less,
    Equal,
    GreaterEqual,
    LessEqual,
}
#[derive(Debug, Clone, Copy)]
pub enum SearchKey {
    Name,
    Cmc,
    Type,
    SuperType,
    MainType,
    SubType,
    Text,
    Color,
    Identity,
    Power,
    Toughness,
    Loyalty,
    KeyWord,
}
#[derive(Enum, EnumSetType, Debug)]
pub enum KeyWord {
    Flying,
    FirstStrike,
    DoubleStrike,
    Deathtouch,
    Decayed,
    Exalted,
    Haste,
    Hexproof,
    Indestructible,
    Lifelink,
    Menace,
    Reach,
    Shadow,
    Trample,
    Vigilance,
}
#[derive(Enum, Debug, Clone, Copy)]
pub enum Counter {
    KeyWord(KeyWord),
    Shield,
    Stun,
    Finality,
    Hone,
}
impl Handles {
    pub fn image(self) -> Handle<Image> {
        Handle::Strong(self.image)
    }
    pub fn material(self) -> Handle<StandardMaterial> {
        Handle::Strong(self.material)
    }
    pub fn is_unique(&self) -> bool {
        Arc::is_unique(&self.image) && Arc::is_unique(&self.material)
    }
    pub fn new(image_handle: Handle<Image>, material_handle: Handle<StandardMaterial>) -> Self {
        let Handle::Strong(image) = image_handle else {
            panic!()
        };
        let Handle::Strong(material) = material_handle else {
            panic!()
        };
        Self { image, material }
    }
}
impl MaybeHandles {
    pub fn is_unique(&self) -> bool {
        match self {
            Self::Some(handle) => handle.is_unique(),
            Self::Waiting | Self::Downloading | Self::None => false,
        }
    }
    #[must_use]
    pub fn handles(&self) -> Option<Handles> {
        match self {
            Self::Waiting | Self::Downloading | Self::None => None,
            Self::Some(handles) => Some(handles.clone()),
        }
    }
}
impl Debug for Types {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "\"")?;
        let mut first = true;
        for ty in self.super_type.types {
            if first {
                first = false;
            } else {
                write!(f, "|")?;
            }
            write!(f, "{ty:?}")?;
        }
        write!(f, "-")?;
        first = true;
        for ty in self.main_type.types {
            if first {
                first = false;
            } else {
                write!(f, "|")?;
            }
            write!(f, "{ty:?}")?;
        }
        write!(f, "-")?;
        first = true;
        for ty in self.sub_type.types {
            if first {
                first = false;
            } else {
                write!(f, "|")?;
            }
            write!(f, "{ty:?}")?;
        }
        write!(f, "\"")
    }
}
impl SetCn {
    pub fn new(set: &str, cn: &str) -> Self {
        Self {
            set: set.into(),
            cn: cn.into(),
        }
    }
}
impl Display for SetCn {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}", self.set, self.cn)
    }
}
impl Debug for Colors {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "\"")?;
        if self.is_white() {
            write!(f, "w")?;
        }
        if self.is_black() {
            write!(f, "u")?;
        }
        if self.is_blue() {
            write!(f, "b")?;
        }
        if self.is_red() {
            write!(f, "r")?;
        }
        if self.is_green() {
            write!(f, "g")?;
        }
        write!(f, "\"")
    }
}
impl Debug for Cost {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "\"")?;
        if self.has_cost {
            if self.total() == 0 {
                write!(f, "0")?;
            } else {
                for _ in 0..self.var {
                    write!(f, "x")?;
                }
                if self.any != 0 {
                    write!(f, "{}", self.any)?;
                }
                for _ in 0..self.colorless {
                    write!(f, "c")?;
                }
                for _ in 0..self.white {
                    write!(f, "w")?;
                }
                for _ in 0..self.blue {
                    write!(f, "u")?;
                }
                for _ in 0..self.black {
                    write!(f, "b")?;
                }
                for _ in 0..self.red {
                    write!(f, "r")?;
                }
                for _ in 0..self.green {
                    write!(f, "g")?;
                }
                for _ in 0..self.snow {
                    write!(f, "s")?;
                }
                for _ in 0..self.pay {
                    write!(f, "p")?;
                }
                for _ in 0..self.hybrid {
                    write!(f, "h")?;
                }
            }
        }
        write!(f, "\"")
    }
}
impl From<&str> for Layout {
    fn from(value: &str) -> Self {
        match value {
            "flip" => Self::Flip,
            "planar" | "split" => Self::Side,
            _ => Self::Normal,
        }
    }
}
impl MainType {
    #[must_use]
    pub fn is_permanent(self) -> bool {
        !matches!(self, Self::Instant | Self::Sorcery)
    }
}
impl Types {
    #[must_use]
    pub fn len(&self) -> usize {
        self.super_type.types.len() + self.main_type.types.len() + self.sub_type.types.len()
    }
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.super_type.types.is_empty()
            && self.main_type.types.is_empty()
            && self.sub_type.types.is_empty()
    }
    #[must_use]
    pub fn is_permanent(&self) -> bool {
        self.main_type.types.iter().any(MainType::is_permanent)
    }
}
impl From<&str> for Types {
    fn from(s: &str) -> Self {
        let mut ret = Self::default();
        for word in s.split(' ') {
            if let Ok(super_type) = SuperType::from_str(word) {
                ret.super_type.types.insert(super_type);
            } else if let Ok(ty) = MainType::from_str(word) {
                ret.main_type.types.insert(ty);
            } else if let Ok(sub_type) = SubType::from_str(word) {
                ret.sub_type.types.insert(sub_type);
            }
        }
        ret
    }
}
impl From<&str> for SuperTypes {
    fn from(s: &str) -> Self {
        let mut ret = Self::default();
        for word in s.split(' ') {
            if let Ok(super_type) = SuperType::from_str(word) {
                ret.types.insert(super_type);
            }
        }
        ret
    }
}
impl From<&str> for MainTypes {
    fn from(s: &str) -> Self {
        let mut ret = Self::default();
        for word in s.split(' ') {
            if let Ok(main_type) = MainType::from_str(word) {
                ret.types.insert(main_type);
            }
        }
        ret
    }
}
impl From<&str> for SubTypes {
    fn from(s: &str) -> Self {
        let mut ret = Self::default();
        for word in s.split(' ') {
            if let Ok(sub_type) = SubType::from_str(word) {
                ret.types.insert(sub_type);
            }
        }
        ret
    }
}
impl FromStr for Colors {
    type Err = ();
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let mut cost = Self::default();
        for c in value.chars() {
            match c {
                'w' => {
                    cost.colors.insert(Color::White);
                }
                'u' => {
                    cost.colors.insert(Color::Blue);
                }
                'b' => {
                    cost.colors.insert(Color::Black);
                }
                'r' => {
                    cost.colors.insert(Color::Red);
                }
                'g' => {
                    cost.colors.insert(Color::Green);
                }
                _ => return Err(()),
            }
        }
        Ok(cost)
    }
}
impl Colors {
    pub fn parse<'a>(value: impl Iterator<Item = &'a str>) -> Self {
        let mut cost = Self::default();
        for c in value {
            match c {
                "W" => {
                    cost.colors.insert(Color::White);
                }
                "U" => {
                    cost.colors.insert(Color::Blue);
                }
                "B" => {
                    cost.colors.insert(Color::Black);
                }
                "R" => {
                    cost.colors.insert(Color::Red);
                }
                "G" => {
                    cost.colors.insert(Color::Green);
                }
                _ => unreachable!(),
            }
        }
        cost
    }
    #[must_use]
    pub fn len(&self) -> usize {
        self.colors.len()
    }
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }
    #[must_use]
    pub fn is_white(&self) -> bool {
        self.colors.contains(Color::White)
    }
    #[must_use]
    pub fn is_black(&self) -> bool {
        self.colors.contains(Color::Black)
    }
    #[must_use]
    pub fn is_blue(&self) -> bool {
        self.colors.contains(Color::Blue)
    }
    #[must_use]
    pub fn is_red(&self) -> bool {
        self.colors.contains(Color::Red)
    }
    #[must_use]
    pub fn is_green(&self) -> bool {
        self.colors.contains(Color::Green)
    }
}
impl From<&str> for Cost {
    fn from(value: &str) -> Self {
        let mut cost = Self::default();
        if value.is_empty() {
            return cost;
        }
        cost.has_cost = true;
        let valueinner = &value[1..value.len() - 1];
        for c in valueinner.split("}{") {
            let mut next = false;
            for c in c.split('/') {
                if next && matches!(c, "W" | "U" | "B" | "R" | "G") {
                    cost.hybrid += 1;
                }
                match c {
                    "W" => cost.white += 1,
                    "U" => cost.blue += 1,
                    "B" => cost.black += 1,
                    "R" => cost.red += 1,
                    "G" => cost.green += 1,
                    "C" => cost.colorless += 1,
                    "P" => cost.pay += 1,
                    "X" | "Y" | "Z" => cost.var += 1,
                    "S" => cost.snow += 1,
                    c => match c.parse::<usize>() {
                        Ok(num) => cost.any += num.saturating_cast::<u8>(),
                        _ => {
                            warn!("not a cost {c}");
                        }
                    },
                }
                next = true;
            }
        }
        cost
    }
}
impl Cost {
    #[must_use]
    pub fn total(&self) -> u8 {
        self.white
            + self.blue
            + self.black
            + self.red
            + self.green
            + self.snow
            + self.colorless
            + self.any
            - self.hybrid
    }
}
impl SubCard {
    pub async fn register_cache(&self) {
        CACHE.lock().await.insert(self.inner.clone()).await;
    }
    #[must_use]
    pub fn from_cache(cache: &CardCache, id: Uuid, quality: Quality) -> Option<Self> {
        let data = cache.cards.get(&id).cloned()?;
        let (face_handles, back_handles) = cache.handles.get(&(id, quality)).cloned()?;
        let mut card = Self {
            inner: SubCardInner {
                data,
                quality,
                face_handles,
                back_handles,
            },
            global_id: 0,
            commander: Commander::Not,
            owner: Player::Zero,
            controller: Player::Zero,
            attributes: CardAttributes::default(),
        };
        card.new_global();
        Some(card)
    }
    pub fn init_cache(&self, cache: &mut CardCache) {
        cache.set_cn.insert(self.data.set_cn.clone(), self.data.id);
        cache.handles.insert(
            (self.data.id, self.quality),
            (self.face_handles.clone(), self.back_handles.clone()),
        );
        cache.cards.insert(self.data.id, self.data.clone());
    }
    #[must_use]
    pub fn get_simple(&self) -> SubCardId {
        SubCardId {
            id: self.data.id,
            global_id: self.global_id,
        }
    }
    pub fn get_power(&self) -> Option<u32> {
        let power = if let Some(power) = self.attributes.power {
            power
        } else {
            NonMaxI32::from(self.face().power?)
        };
        Some(
            (power.get()
                + self
                    .attributes
                    .plus_one_counters
                    .map_or_default(NonZero::get))
            .max(0)
            .cast_unsigned(),
        )
    }
    pub fn get_toughness(&self) -> Option<u32> {
        let toughness = if let Some(toughness) = self.attributes.toughness {
            toughness
        } else {
            NonMaxI32::from(self.face().toughness?)
        };
        Some(
            (toughness.get()
                + self
                    .attributes
                    .plus_one_counters
                    .map_or_default(NonZero::get))
            .max(0)
            .cast_unsigned(),
        )
    }
    pub fn get_amount(&self) -> u32 {
        self.attributes.amount.map_or(1, NonZero::get)
    }
    pub fn can_be_in_combat(&self) -> bool {
        self.get_power().is_some() && self.get_toughness().is_some()
    }
    pub fn has_first_strike_damage(&self) -> bool {
        self.has(KeyWord::FirstStrike) || self.has(KeyWord::DoubleStrike)
    }
    pub fn has_normal_strike_damage(&self) -> bool {
        !self.has(KeyWord::FirstStrike) || self.has(KeyWord::DoubleStrike)
    }
    pub fn has(&self, keyword: KeyWord) -> bool {
        self.attributes.counters[Counter::KeyWord(keyword)].is_some()
            || self.face().keywords.contains(keyword)
    }
    pub fn get_mut(&mut self, keyword: KeyWord) -> &mut Option<NonZero<u32>> {
        &mut self.attributes.counters[Counter::KeyWord(keyword)]
    }
}
impl Card {
    #[must_use]
    pub fn get_simple(&self) -> CardId {
        CardId {
            subcard: self.subcard.get_simple(),
            attributes: self.subcard.attributes.clone(),
        }
    }
    #[must_use]
    pub fn is_modified(&self) -> bool {
        !self.equiped.is_empty() || self.has_counters()
    }
    #[must_use]
    pub fn has_counters(&self) -> bool {
        self.subcard.attributes.power.is_some()
            || self.subcard.attributes.toughness.is_some()
            || self.subcard.attributes.plus_one_counters.is_some()
            || self.subcard.attributes.loyalty.is_some()
            || self.subcard.attributes.misc.is_some()
            || self.subcard.attributes.defense.is_some()
            || self
                .subcard
                .attributes
                .counters
                .iter()
                .any(|(_, c)| c.is_some())
    }
    #[must_use]
    pub fn filter(&self, text: &str) -> bool {
        self.subcard.filter(text)
    }
    #[must_use]
    pub fn flatten(mut self) -> Vec<SubCard> {
        let mut vec = Vec::with_capacity(self.equiped.len() + 1);
        let drain = mem::take(&mut self.equiped);
        vec.extend(drain);
        vec.push(self.subcard);
        vec
    }
    #[must_use]
    pub fn iter(&self) -> CardIter<'_> {
        CardIter {
            subcard: &self.subcard,
            equiped: self.equiped.iter(),
            started: false,
        }
    }
    #[must_use]
    pub fn iter_mut(&mut self) -> CardIterMut<'_> {
        CardIterMut {
            subcard: &raw mut self.subcard,
            equiped: self.equiped.iter_mut(),
            started: false,
        }
    }
    #[must_use]
    pub fn get(&self, idx: usize) -> Option<&SubCard> {
        if idx == 0 {
            Some(&self.subcard)
        } else {
            self.equiped.get(idx - 1)
        }
    }
    #[must_use]
    pub fn get_mut(&mut self, idx: usize) -> Option<&mut SubCard> {
        if idx == 0 {
            Some(&mut self.subcard)
        } else {
            self.equiped.get_mut(idx - 1)
        }
    }
}
impl<'a> IntoIterator for &'a Card {
    type Item = &'a SubCard;
    type IntoIter = CardIter<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl<'a> IntoIterator for &'a mut Card {
    type Item = &'a mut SubCard;
    type IntoIter = CardIterMut<'a>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
impl<'a> Iterator for CardIter<'a> {
    type Item = &'a SubCard;
    fn next(&mut self) -> Option<Self::Item> {
        if self.started {
            self.equiped.next()
        } else {
            self.started = true;
            Some(self.subcard)
        }
    }
}
impl DoubleEndedIterator for CardIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let back = self.equiped.next_back();
        if back.is_some() {
            back
        } else if self.started {
            None
        } else {
            self.started = true;
            Some(self.subcard)
        }
    }
}
impl ExactSizeIterator for CardIter<'_> {
    fn len(&self) -> usize {
        1 + self.equiped.len()
    }
}
impl ExactSizeIterator for CardIterMut<'_> {
    fn len(&self) -> usize {
        1 + self.equiped.len()
    }
}
impl<'a> Iterator for CardIterMut<'a> {
    type Item = &'a mut SubCard;
    fn next(&mut self) -> Option<Self::Item> {
        if self.started {
            self.equiped.next()
        } else {
            self.started = true;
            unsafe { self.subcard.as_mut() }
        }
    }
}
impl DoubleEndedIterator for CardIterMut<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        let back = self.equiped.next_back();
        if back.is_some() {
            back
        } else if self.started {
            None
        } else {
            self.started = true;
            unsafe { self.subcard.as_mut() }
        }
    }
}
impl SubCard {
    #[must_use]
    pub fn filter(&self, text: &str) -> bool {
        self.data.front.filter(text) || self.data.back.as_ref().is_some_and(|c| c.filter(text))
    }
    #[must_use]
    pub fn face(&self) -> &CardInfo {
        if self.attributes.transformed
            && let Some(back) = &self.data.back
        {
            back
        } else {
            &self.data.front
        }
    }
    #[must_use]
    pub fn back(&self) -> Option<&CardInfo> {
        if self.attributes.transformed {
            Some(&self.data.front)
        } else {
            self.data.back.as_deref()
        }
    }
    #[must_use]
    pub fn image_node(&self, default: Handle<Image>) -> ImageNode {
        match self.face().layout {
            Layout::Flip if self.attributes.transformed => ImageNode {
                image: if let Some(handles) = self.face_handles.handles() {
                    handles.image()
                } else {
                    default
                },
                flip_x: true,
                flip_y: true,
                ..ImageNode::default()
            },
            _ => ImageNode::new(if let Some(handles) = self.face_handles() {
                handles.image()
            } else {
                default
            }),
        }
    }
    #[must_use]
    pub fn ui_rotated(&self) -> bool {
        self.face().layout.is_side()
    }
    #[must_use]
    pub fn face_handles(&self) -> Option<Handles> {
        self.face_maybe_handles().handles()
    }
    #[must_use]
    pub fn back_handles(&self) -> Option<Handles> {
        self.back_maybe_handles().handles()
    }
    #[must_use]
    pub fn face_maybe_handles(&self) -> &MaybeHandles {
        if self.attributes.transformed && !matches!(self.data.front.layout, Layout::Flip) {
            &self.back_handles
        } else {
            &self.face_handles
        }
    }
    #[must_use]
    pub fn back_maybe_handles(&self) -> &MaybeHandles {
        if self.attributes.transformed && !matches!(self.data.front.layout, Layout::Flip) {
            &self.face_handles
        } else {
            &self.back_handles
        }
    }
}
impl Layout {
    pub fn is_side(self) -> bool {
        matches!(self, Layout::Side)
    }
}
impl CardInfo {
    #[must_use]
    pub fn filter(&self, text: &str) -> bool {
        let textlower = text.to_ascii_lowercase();
        let texttrim = textlower.trim();
        let pairs = get_pairs(texttrim);
        pairs
            .into_iter()
            .all(|(n, k, v, o)| self.filter_pair(n, k, v, o))
    }
    #[must_use]
    pub fn filter_pair(&self, negate: bool, key: SearchKey, value: &str, ordering: Order) -> bool {
        let res = match key {
            SearchKey::Name => self.name.to_ascii_lowercase().contains(value),
            SearchKey::Cmc => {
                if let Ok(v) = value.parse() {
                    self.mana_cost.total().cmp(&v) == ordering
                } else {
                    return false;
                }
            }
            SearchKey::Type => {
                if let Ok(count) = value.parse::<usize>() {
                    self.type_line.len().cmp(&count) == ordering
                } else if let Some(order) = self.type_line.partial_cmp(&Types::from(value)) {
                    order == ordering
                } else {
                    return false;
                }
            }
            SearchKey::SuperType => {
                if let Ok(count) = value.parse::<usize>() {
                    self.type_line.super_type.types.len().cmp(&count) == ordering
                } else if let Some(order) = self
                    .type_line
                    .super_type
                    .partial_cmp(&SuperTypes::from(value))
                {
                    order == ordering
                } else {
                    return false;
                }
            }
            SearchKey::MainType => {
                if let Ok(count) = value.parse::<usize>() {
                    self.type_line.main_type.types.len().cmp(&count) == ordering
                } else if let Some(order) = self
                    .type_line
                    .main_type
                    .partial_cmp(&MainTypes::from(value))
                {
                    order == ordering
                } else {
                    return false;
                }
            }
            SearchKey::SubType => {
                if let Ok(count) = value.parse::<usize>() {
                    self.type_line.sub_type.types.len().cmp(&count) == ordering
                } else if let Some(order) =
                    self.type_line.sub_type.partial_cmp(&SubTypes::from(value))
                {
                    order == ordering
                } else {
                    return false;
                }
            }
            SearchKey::Text => self.oracle_text.to_ascii_lowercase().contains(value),
            SearchKey::KeyWord => {
                let mut set = EnumSet::new();
                for val in value.split(',') {
                    let Ok(kw) = KeyWord::from_str(val) else {
                        return false;
                    };
                    set.insert(kw);
                }
                self.keywords.cmp(&set) == ordering
            }
            SearchKey::Color => {
                if let Ok(count) = value.parse::<usize>() {
                    self.colors.len().cmp(&count) == ordering
                } else if let Ok(col) = Colors::from_str(value)
                    && let Some(order) = self.colors.partial_cmp(&col)
                {
                    order == ordering
                } else {
                    return false;
                }
            }
            SearchKey::Identity => {
                if let Ok(count) = value.parse::<usize>() {
                    self.color_identity.len().cmp(&count) == ordering
                } else if let Ok(col) = Colors::from_str(value)
                    && let Some(order) = self.color_identity.partial_cmp(&col)
                {
                    order == ordering
                } else {
                    return false;
                }
            }
            SearchKey::Power => {
                if let Some(power) = self.power
                    && let Ok(v) = value.parse()
                {
                    power.cmp(&v) == ordering
                } else {
                    return false;
                }
            }
            SearchKey::Loyalty => {
                if let Some(loyalty) = self.loyalty
                    && let Ok(v) = value.parse()
                {
                    loyalty.cmp(&v) == ordering
                } else {
                    return false;
                }
            }
            SearchKey::Toughness => {
                if let Some(toughness) = self.toughness
                    && let Ok(v) = value.parse()
                {
                    toughness.cmp(&v) == ordering
                } else {
                    return false;
                }
            }
        };
        if negate { !res } else { res }
    }
}
impl PartialEq<Order> for Ordering {
    fn eq(&self, other: &Order) -> bool {
        match other {
            Order::Greater => matches!(self, Ordering::Greater),
            Order::Less => matches!(self, Ordering::Less),
            Order::Equal => matches!(self, Ordering::Equal),
            Order::GreaterEqual => matches!(self, Ordering::Greater | Ordering::Equal),
            Order::LessEqual => matches!(self, Ordering::Less | Ordering::Equal),
        }
    }
}
#[must_use]
fn get_pairs(text: &str) -> Vec<(bool, SearchKey, &str, Order)> {
    let mut quotes = false;
    let mut quoted = false;
    let mut order = None;
    let mut k = 0;
    let mut v = 0;
    let mut pairs = Vec::new();
    let mut key = None;
    let mut negate = false;
    for (i, c) in text.char_indices() {
        match c {
            '!' => negate = true,
            '\"' => {
                quoted = true;
                quotes = !quotes;
            }
            '=' if !quotes => {
                v = i + 1;
                if order.is_none() {
                    key = get_key(&text[if negate { k + 1 } else { k }..i]);
                    if key.is_some() {
                        order = Some(Order::Equal);
                    }
                } else if matches!(order, Some(Order::Greater)) {
                    order = Some(Order::GreaterEqual);
                } else if matches!(order, Some(Order::Less)) {
                    order = Some(Order::LessEqual);
                }
            }
            '<' if !quotes => {
                v = i + 1;
                if order.is_none() {
                    key = get_key(&text[if negate { k + 1 } else { k }..i]);
                    if key.is_some() {
                        order = Some(Order::Less);
                    }
                }
            }
            ':' if !quotes => {
                v = i + 1;
                if order.is_none() {
                    key = get_key(&text[if negate { k + 1 } else { k }..i]);
                    if key.is_some() {
                        order = Some(Order::GreaterEqual);
                    }
                }
            }
            '>' if !quotes => {
                v = i + 1;
                if order.is_none() {
                    key = get_key(&text[if negate { k + 1 } else { k }..i]);
                    if key.is_some() {
                        order = Some(Order::Greater);
                    }
                }
            }
            ' ' if !quotes => {
                if let Some(order_inner) = order
                    && let Some(key_inner) = key
                {
                    pairs.push((
                        negate,
                        key_inner,
                        if quoted {
                            &text[v + 1..i - 1]
                        } else {
                            &text[v..i]
                        },
                        order_inner,
                    ));
                    k = i + 1;
                }
                order = None;
                quoted = false;
                negate = false;
            }
            _ => {}
        }
    }
    if let Some(order_inner) = order
        && let Some(key_inner) = key
    {
        if quoted && let Some(sub) = text.get(v + 1..text.len() - 1) {
            pairs.push((negate, key_inner, sub, order_inner));
        } else {
            pairs.push((negate, key_inner, &text[v..], order_inner));
        }
    } else {
        pairs.push((false, SearchKey::Name, &text[k..], Order::Equal));
    }
    pairs
}
fn get_key(key: &str) -> Option<SearchKey> {
    Some(match key {
        "name" | "n" => SearchKey::Name,
        "cmc" | "cost" => SearchKey::Cmc,
        "type" | "t" => SearchKey::Type,
        "super_type" | "ut" => SearchKey::SuperType,
        "main_type" | "mt" => SearchKey::MainType,
        "sub_type" | "st" => SearchKey::SubType,
        "text" | "o" => SearchKey::Text,
        "color" | "c" => SearchKey::Color,
        "power" | "p" => SearchKey::Power,
        "loyalty" | "l" => SearchKey::Loyalty,
        "toughness" | "h" => SearchKey::Toughness,
        "keyword" | "kw" => SearchKey::KeyWord,
        _ => return None,
    })
}
impl From<SubCard> for Card {
    fn from(subcard: SubCard) -> Self {
        Self {
            subcard,
            ..Self::default()
        }
    }
}
impl From<SubCardInner> for SubCard {
    fn from(inner: SubCardInner) -> Self {
        let mut card = Self {
            inner,
            global_id: 0,
            commander: Commander::Not,
            owner: Player::Zero,
            controller: Player::Zero,
            attributes: CardAttributes::default(),
        };
        card.new_global();
        card
    }
}
impl From<CardData> for SubCard {
    fn from(inner: CardData) -> Self {
        Self::from(SubCardInner::from(inner))
    }
}
impl From<CardData> for SubCardInner {
    fn from(inner: CardData) -> Self {
        Self {
            data: Arc::new(inner),
            ..Self::default()
        }
    }
}
impl SubCard {
    pub fn new_global(&mut self) {
        let mut rng = make_rng::<StdRng>();
        self.global_id = rng.next_u64();
    }
}
impl Clone for SubCard {
    fn clone(&self) -> Self {
        let mut new = Self {
            inner: self.inner.clone(),
            global_id: 0,
            commander: Commander::Not,
            owner: Player::Zero,
            controller: Player::Zero,
            attributes: self.attributes.clone(),
        };
        new.new_global();
        new
    }
}
impl Deref for SubCard {
    type Target = SubCardInner;
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}
impl DerefMut for SubCard {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}
impl FromStr for KeyWord {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s.to_ascii_lowercase().as_str() {
            "flying" => Self::Flying,
            "first strike" => Self::FirstStrike,
            "double strike" => Self::DoubleStrike,
            "deathtouch" => Self::Deathtouch,
            "decayed" => Self::Decayed,
            "exalted" => Self::Exalted,
            "haste" => Self::Haste,
            "hexproof" => Self::Hexproof,
            "indestructible" => Self::Indestructible,
            "lifelink" => Self::Lifelink,
            "menace" => Self::Menace,
            "reach" => Self::Reach,
            "shadow" => Self::Shadow,
            "trample" => Self::Trample,
            "vigilance" => Self::Vigilance,
            _ => return Err(()),
        })
    }
}
impl KeyWord {
    pub fn get_str(self) -> &'static str {
        match self {
            Self::Flying => "flying",
            Self::FirstStrike => "firststrike",
            Self::DoubleStrike => "doublestrike",
            Self::Deathtouch => "deathtouch",
            Self::Decayed => "decayed",
            Self::Exalted => "exalted",
            Self::Haste => "haste",
            Self::Hexproof => "hexproof",
            Self::Indestructible => "indestructible",
            Self::Lifelink => "lifelink",
            Self::Menace => "menace",
            Self::Reach => "reach",
            Self::Shadow => "shadow",
            Self::Trample => "trample",
            Self::Vigilance => "vigilance",
        }
    }
}
impl PartialOrd for CardInfo {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(
            self.mana_cost
                .partial_cmp(&other.mana_cost)?
                .then(self.colors.partial_cmp(&other.colors)?)
                .then(self.name.partial_cmp(&other.name)?),
        )
    }
}
impl PartialOrd for Cost {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.total().partial_cmp(&other.total())
    }
}
impl PartialOrd for Colors {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(
            self.colors
                .len()
                .partial_cmp(&other.colors.len())?
                .then(self.colors.partial_cmp(&other.colors)?),
        )
    }
}
