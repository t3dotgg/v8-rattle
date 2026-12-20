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
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::compiler::turboshaft::access_builder::FieldAccessTS_Union_HeapNumber_Oddball_Float64;

// TODO(nicohartmann): Rename this to `FieldAccess` and rely on proper
// namespaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessTS_HeapNumber_Float64 {
    pub base: FieldAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessTS_Name_Word32 {
    pub base: FieldAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessTS_Object_Map {
    pub base: FieldAccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldAccessTS_String__Word32 {
    pub base: FieldAccess,
}

impl FieldAccessTS_HeapNumber_Float64 {
    #[inline]
    pub unsafe fn new(base: *const FieldAccess) -> Self { Self { base: *base } }
}

impl FieldAccessTS_Name_Word32 {
    #[inline]
    pub unsafe fn new(base: *const FieldAccess) -> Self { Self { base: *base } }
}

impl FieldAccessTS_Object_Map {
    #[inline]
    pub unsafe fn new(base: *const FieldAccess) -> Self { Self { base: *base } }
}

impl FieldAccessTS_String__Word32 {
    #[inline]
    pub unsafe fn new(base: *const FieldAccess) -> Self { Self { base: *base } }
}

// TODO(nicohartmann): Rename this to `ElementAccess` and rely on proper
// namespaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessTS_Object_Object {
    pub base_is_tagged: BaseTaggedness,
    pub header_size: i32,
    pub type_: Type,
    pub machine_type: MachineType,
    pub write_barrier_kind: WriteBarrierKind,
    pub is_array_buffer_load: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessTS_SeqOneByteString_Word32 {
    pub base_is_tagged: BaseTaggedness,
    pub header_size: i32,
    pub type_: Type,
    pub machine_type: MachineType,
    pub write_barrier_kind: WriteBarrierKind,
    pub is_array_buffer_load: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessTS_SeqTwoByteString_Word32 {
    pub base_is_tagged: BaseTaggedness,
    pub header_size: i32,
    pub type_: Type,
    pub machine_type: MachineType,
    pub write_barrier_kind: WriteBarrierKind,
    pub is_array_buffer_load: bool,
}

impl ElementAccessTS_Object_Object {
    #[inline]
    pub unsafe fn new(base: *const ElementAccess, is_array_buffer_load: bool) -> Self {
        let mut this = Self {
            base_is_tagged: 0,
            header_size: 0,
            type_: rt::room!(Type),
            machine_type: rt::room!(MachineType),
            write_barrier_kind: 0,
            is_array_buffer_load: false,
        };
        *(&raw mut this as *mut ElementAccess) = *base;
        this.is_array_buffer_load = is_array_buffer_load;
        this
    }
}

impl ElementAccessTS_SeqOneByteString_Word32 {
    #[inline]
    pub unsafe fn new(base: *const ElementAccess, is_array_buffer_load: bool) -> Self {
        let mut this = Self {
            base_is_tagged: 0,
            header_size: 0,
            type_: rt::room!(Type),
            machine_type: rt::room!(MachineType),
            write_barrier_kind: 0,
            is_array_buffer_load: false,
        };
        *(&raw mut this as *mut ElementAccess) = *base;
        this.is_array_buffer_load = is_array_buffer_load;
        this
    }
}

impl ElementAccessTS_SeqTwoByteString_Word32 {
    #[inline]
    pub unsafe fn new(base: *const ElementAccess, is_array_buffer_load: bool) -> Self {
        let mut this = Self {
            base_is_tagged: 0,
            header_size: 0,
            type_: rt::room!(Type),
            machine_type: rt::room!(MachineType),
            write_barrier_kind: 0,
            is_array_buffer_load: false,
        };
        *(&raw mut this as *mut ElementAccess) = *base;
        this.is_array_buffer_load = is_array_buffer_load;
        this
    }
}

// TODO(nicohartmann): Rename this to `AccessBuilder` and rely on proper
// namespaces.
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
    pub unsafe fn ForMap(write_barrier: WriteBarrierKind) -> FieldAccessTS_Object_Map {
        FieldAccessTS_Object_Map::new(&AccessBuilder::ForMap(write_barrier, SharedFlag::base_new_bool_ref_758fd(false)))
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
    pub unsafe fn ForOrderedHashMapEntryValue() -> ElementAccessTS_Object_Object {
        ElementAccessTS_Object_Object::new(&AccessBuilder::ForOrderedHashMapEntryValue(), false)
    }
}
