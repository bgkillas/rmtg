use crate::net::GlobalId;
use avian3d::prelude::{AngularVelocity, LinearVelocity};
use bevy::prelude::Transform;
use bevy_p2p::bitcode::{self, Decode, Encode};
use core::gca;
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
coder_impl!(LinearVelocity);
coder_impl!(AngularVelocity);
coder_impl!((GlobalId, Transform, LinearVelocity, AngularVelocity));
