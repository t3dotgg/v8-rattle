// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/access-builder.h

use crate::opaque::SharedFlagTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::index::{FloatWithBits, WordWithBits};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String_};
use crate::src::objects::union::internal_Union_e13b5;

/// TODO(nicohartmann): Rename this to `FieldAccess` and rely on proper
/// namespaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessTS<Class, T> {
    pub base: FieldAccess,
    pub _of: std::marker::PhantomData<(Class, T)>,
}

pub type FieldAccessTS_HeapNumber_Float64 = FieldAccessTS<HeapNumber, FloatWithBits<64>>;

pub type FieldAccessTS_Name_Word32 = FieldAccessTS<Name, WordWithBits<32>>;

pub type FieldAccessTS_String__Word32 = FieldAccessTS<String_, WordWithBits<32>>;

pub type FieldAccessTS_Union_HeapNumber_Oddball_Float64 =
    FieldAccessTS<internal_Union_e13b5<HeapNumber, Oddball>, FloatWithBits<64>>;

impl<Class: Copy, T: Copy> FieldAccessTS<Class, T> {
    #[inline]
    pub unsafe fn new(base: *const FieldAccess) -> Self { Self { base: *base, _of: std::marker::PhantomData } }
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
    pub _of: std::marker::PhantomData<(Class, T)>,
}

pub type ElementAccessTS_SeqOneByteString_Word32 = ElementAccessTS<SeqOneByteString, WordWithBits<32>>;

pub type ElementAccessTS_SeqTwoByteString_Word32 = ElementAccessTS<SeqTwoByteString, WordWithBits<32>>;

impl<Class: Copy, T: Copy> ElementAccessTS<Class, T> {
    #[inline]
    pub unsafe fn new(base: *const ElementAccess, is_array_buffer_load: bool) -> Self {
        let mut this = Self {
            base_is_tagged: 0,
            header_size: 0,
            type_: rt::room!(Type),
            machine_type: rt::room!(MachineType),
            write_barrier_kind: 0,
            is_array_buffer_load: false,
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut ElementAccess) = *base;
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
    pub unsafe fn ForStringLength() -> FieldAccessTS_String__Word32 {
        FieldAccessTS_String__Word32::new(&AccessBuilder::ForStringLength())
    }

    #[inline]
    pub unsafe fn ForNameRawHashField() -> FieldAccessTS_Name_Word32 {
        FieldAccessTS_Name_Word32::new(&AccessBuilder::ForNameRawHashField())
    }

    #[inline]
    pub unsafe fn ForHeapNumberValue() -> FieldAccessTS_HeapNumber_Float64 {
        FieldAccessTS_HeapNumber_Float64::new(&AccessBuilder::ForHeapNumberValue())
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ForHeapNumberOrOddballValue() -> FieldAccessTS_Union_HeapNumber_Oddball_Float64 {
        FieldAccessTS_Union_HeapNumber_Oddball_Float64::new(&AccessBuilder::ForHeapNumberOrOddballValue())
    }

    #[inline]
    pub unsafe fn ForMap(write_barrier: WriteBarrierKind) -> FieldAccessTS<Object, Map> {
        FieldAccessTS::<Object, Map>::new(&AccessBuilder::ForMap(
            write_barrier,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        ))
    }

    #[inline]
    pub unsafe fn ForSeqOneByteStringCharacter() -> ElementAccessTS_SeqOneByteString_Word32 {
        ElementAccessTS_SeqOneByteString_Word32::new(&AccessBuilder::ForSeqOneByteStringCharacter(), false)
    }

    #[inline]
    pub unsafe fn ForSeqTwoByteStringCharacter() -> ElementAccessTS_SeqTwoByteString_Word32 {
        ElementAccessTS_SeqTwoByteString_Word32::new(&AccessBuilder::ForSeqTwoByteStringCharacter(), false)
    }

    #[inline]
    pub unsafe fn ForOrderedHashMapEntryValue() -> ElementAccessTS<Object, Object> {
        ElementAccessTS::<Object, Object>::new(&AccessBuilder::ForOrderedHashMapEntryValue(), false)
    }
}
