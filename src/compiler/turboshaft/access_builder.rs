// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/access-builder.h

use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::index::{Float64, Word32};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::Oddball;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::Union;

/// TODO(nicohartmann): Rename this to `FieldAccess` and rely on proper
/// namespaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessTS<Class, T> {
    pub base: FieldAccess,
    pub _of: PhantomData<(Class, T)>,
}

rt::derives!([Class: Copy, T: Copy] FieldAccessTS<Class, T>, base: FieldAccess);

impl<Class: Copy, T: Copy> FieldAccessTS<Class, T> {
    #[inline]
    pub unsafe fn new(base: Ptr<FieldAccess>) -> Self { Self { base: *base, _of: PhantomData } }
}

/// TODO(nicohartmann): Rename this to `ElementAccess` and rely on proper
/// namespaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessTS<Class, T> {
    /// specifies if the base pointer is tagged.
    pub base_is_tagged: BaseTaggedness,
    /// size of the header, without tag.
    pub header_size: i32,
    /// type of the element.
    pub type_: Type,
    /// machine type of the element.
    pub machine_type: MachineType,
    /// write barrier hint.
    pub write_barrier_kind: WriteBarrierKind,
    pub is_array_buffer_load: bool,
    pub _of: PhantomData<(Class, T)>,
}

impl<Class: Copy, T: Copy> ElementAccessTS<Class, T> {
    #[inline]
    pub unsafe fn new(base: Ptr<ElementAccess>, is_array_buffer_load: bool) -> Self {
        let mut this = Self {
            base_is_tagged: BaseTaggedness::UntaggedBase,
            header_size: 0,
            type_: rt::room!(Type),
            machine_type: rt::room!(MachineType),
            write_barrier_kind: WriteBarrierKind::NoWriteBarrier,
            is_array_buffer_load: false,
            _of: PhantomData,
        };
        *this.p().cast::<ElementAccess>().m() = *base;
        this.is_array_buffer_load = is_array_buffer_load;
        this
    }
}

/// TODO(nicohartmann): Rename this to `AccessBuilder` and rely on proper
/// namespaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessBuilderTS {
    pub _empty: u8,
}

impl AccessBuilderTS {
    #[inline]
    pub unsafe fn for_string_length() -> FieldAccessTS<String, Word32> {
        FieldAccessTS::new(Ptr::to(&mut AccessBuilder::for_string_length()))
    }

    #[inline]
    pub unsafe fn for_name_raw_hash_field() -> FieldAccessTS<Name, Word32> {
        FieldAccessTS::new(Ptr::to(&mut AccessBuilder::for_name_raw_hash_field()))
    }

    #[inline]
    pub unsafe fn for_heap_number_value() -> FieldAccessTS<HeapNumber, Float64> {
        FieldAccessTS::new(Ptr::to(&mut AccessBuilder::for_heap_number_value()))
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn for_heap_number_or_oddball_value() -> FieldAccessTS<Union<HeapNumber, Oddball>, Float64> {
        FieldAccessTS::new(Ptr::to(&mut AccessBuilder::for_heap_number_or_oddball_value()))
    }

    #[inline]
    pub unsafe fn for_map(write_barrier: WriteBarrierKind) -> FieldAccessTS<Object, Map> {
        FieldAccessTS::new(Ptr::to(&mut AccessBuilder::for_map(write_barrier, SharedFlag::new(false))))
    }

    #[inline]
    pub unsafe fn for_seq_one_byte_string_character() -> ElementAccessTS<SeqOneByteString, Word32> {
        ElementAccessTS::new(Ptr::to(&mut AccessBuilder::for_seq_one_byte_string_character()), false)
    }

    #[inline]
    pub unsafe fn for_seq_two_byte_string_character() -> ElementAccessTS<SeqTwoByteString, Word32> {
        ElementAccessTS::new(Ptr::to(&mut AccessBuilder::for_seq_two_byte_string_character()), false)
    }

    #[inline]
    pub unsafe fn for_ordered_hash_map_entry_value() -> ElementAccessTS<Object, Object> {
        ElementAccessTS::new(Ptr::to(&mut AccessBuilder::for_ordered_hash_map_entry_value()), false)
    }
}
