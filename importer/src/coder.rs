use crate::card::{Color, Counter, KeyWord, MainType, SubType, SuperType};
use bevy::math::Vec3;
use bevy::prelude::Transform;
use bitcode::{Decode, Encode};
use core::gca;
use enum_map::EnumMap;
use enumset::EnumSet;
use nonmax::{NonMaxI32, NonMaxU32};
use std::num::NonZero;
use uuid::Uuid;
pub trait FixedSize: Sized + Copy {
    #[rustc_always_gca]
    const SIZE: usize;
}
#[derive(Encode, Decode)]
#[repr(transparent)]
pub struct DataCoder<T: FixedSize> {
    pub data: [u8; gca!(T::SIZE)],
}
macro_rules! coder {
    ($ty:ty) => {
        impl FixedSize for $ty {
            const SIZE: usize = core::gca!(const { size_of::<$ty>() });
        }
        impl From<&$ty> for DataCoder<$ty> {
            fn from(value: &$ty) -> Self {
                unsafe { std::mem::transmute_copy(value) }
            }
        }
        impl From<DataCoder<$ty>> for $ty {
            fn from(value: DataCoder<$ty>) -> Self {
                unsafe { std::mem::transmute(value) }
            }
        }
    };
}
#[derive(Encode, Decode)]
#[repr(transparent)]
pub struct DataCoderBox<T: FixedSize> {
    pub data: [u8; gca!(T::SIZE)],
}
#[expect(unused)]
macro_rules! coder_box {
    ($ty:ty) => {
        impl FixedSize for $ty {
            const SIZE: usize = core::gca!(const { size_of::<$ty>() });
        }
        impl From<&Box<$ty>> for DataCoderBox<$ty> {
            fn from(value: &Box<$ty>) -> Self {
                unsafe { std::mem::transmute_copy(value) }
            }
        }
        impl From<DataCoderBox<$ty>> for Box<$ty> {
            fn from(value: DataCoderBox<$ty>) -> Self {
                Box::new(unsafe { std::mem::transmute::<DataCoderBox<$ty>, $ty>(value) })
            }
        }
    };
}
coder!(EnumSet<SuperType>);
coder!(EnumSet<MainType>);
coder!(EnumSet<SubType>);
coder!(EnumSet<Color>);
coder!(EnumSet<KeyWord>);
coder!(EnumMap<Counter, Option<NonZero<u32>>>);
coder!(Option<NonMaxU32>);
coder!(Option<NonMaxI32>);
coder!(Vec3);
coder!(Option<Vec3>);
coder!(Transform);
coder!(Uuid);
#[derive(Encode, Decode)]
#[repr(transparent)]
pub struct DataCoderBoxUuid {
    pub data: Box<[u128]>,
}
impl From<&Box<[Uuid]>> for DataCoderBoxUuid {
    fn from(value: &Box<[Uuid]>) -> Self {
        Self {
            data: value.iter().map(Uuid::as_u128).collect(),
        }
    }
}
impl From<DataCoderBoxUuid> for Box<[Uuid]> {
    fn from(value: DataCoderBoxUuid) -> Self {
        value.data.into_iter().map(Uuid::from_u128).collect()
    }
}
