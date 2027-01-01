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
#[derive(Encode, Decode)]
#[repr(transparent)]
pub struct DataCoderBox<T: FixedSize> {
    pub data: Box<[[u8; gca!(T::SIZE)]]>,
}
#[macro_export]
macro_rules! coder_impl {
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
        impl From<&Box<[$ty]>> for DataCoderBox<$ty> {
            fn from(value: &Box<[$ty]>) -> Self {
                Self {
                    data: value
                        .iter()
                        .map(|v| unsafe { std::mem::transmute_copy(v) })
                        .collect(),
                }
            }
        }
        impl From<DataCoderBox<$ty>> for Box<[$ty]> {
            fn from(value: DataCoderBox<$ty>) -> Self {
                value
                    .data
                    .into_iter()
                    .map(|v| unsafe { std::mem::transmute(v) })
                    .collect()
            }
        }
    };
}
coder_impl!(EnumSet<SuperType>);
coder_impl!(EnumSet<MainType>);
coder_impl!(EnumSet<SubType>);
coder_impl!(EnumSet<Color>);
coder_impl!(EnumSet<KeyWord>);
coder_impl!(EnumMap<Counter, Option<NonZero<u32>>>);
coder_impl!(Option<NonMaxU32>);
coder_impl!(Option<NonMaxI32>);
coder_impl!(Vec3);
coder_impl!(Option<Vec3>);
coder_impl!(Transform);
coder_impl!(Uuid);
