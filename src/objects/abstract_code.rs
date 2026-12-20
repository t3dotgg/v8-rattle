// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/abstract-code-inl.h, src/objects/abstract-code.cc, src/objects/abstract-code.h

use crate::builtin_definitions::builtin;
use crate::src::builtins::builtins::Builtin;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{sbx_cast, trusted_cast_ptr};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::is_code_map;
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsCode};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedUnion};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::utils::utils::BytecodeOffset;
#[cfg(feature = "dchecks")]
use crate::{src::objects::instance_type::is_bytecode_array_map};

/// AbstractCode is a helper wrapper around {Code|BytecodeArray}.
/// TODO(jgruber): Consider removing this wrapper as it's mainly used for
/// profiling. Perhaps methods should be specialized instead of this wrapper
/// class?
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractCode {
    pub base: HeapObject,
}

#[inline]
pub unsafe fn eq(lhs: Tagged<AbstractCode>, rhs: Tagged<AbstractCode>) -> bool {
    lhs.base.base.ptr() == rhs.base.base.ptr()
}

impl AbstractCode {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn instruction_size(this: *mut Self) -> i32 {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) {
            Code::instruction_size(Self::get_code(this).arrow())
        } else {
            BytecodeArray::length(Self::get_bytecode_array(this).arrow())
        }
    }

    /// Return the source position table for interpreter code.
    #[inline]
    pub unsafe fn source_position_table(
        this: *mut Self,
        isolate: *mut Isolate,
        sfi: Tagged<SharedFunctionInfo>,
    ) -> Tagged<TrustedByteArray> {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) {
            Code::source_position_table_with_isolate(Self::get_code(this).arrow(), isolate, sfi)
        } else {
            BytecodeArray::source_position_table(Self::get_bytecode_array(this).arrow())
        }
    }

    /// Returns the size of instructions and the metadata.
    #[inline]
    pub unsafe fn size_including_metadata(this: *mut Self) -> i32 {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) {
            Code::size_including_metadata(Self::get_code(this).arrow())
        } else {
            BytecodeArray::size_including_metadata(Self::get_bytecode_array(this).arrow())
        }
    }

    #[inline]
    pub unsafe fn instruction_start(this: *mut Self) -> usize {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) {
            Code::instruction_start(Self::get_code(this).arrow())
        } else {
            BytecodeArray::get_first_bytecode_address(Self::get_bytecode_array(this).arrow())
        }
    }

    #[inline]
    pub unsafe fn instruction_end(this: *mut Self) -> usize {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) {
            Code::instruction_end(Self::get_code(this).arrow())
        } else {
            rt::dcheck!(is_bytecode_array_map(map_object));
            let bytecode_array = Self::get_bytecode_array(this);
            BytecodeArray::get_first_bytecode_address(bytecode_array.arrow())
                .wrapping_add(BytecodeArray::length(bytecode_array.arrow()) as usize)
        }
    }

    /// Returns true if pc is inside this object's instructions.
    #[inline]
    pub unsafe fn contains(this: *mut Self, isolate: *mut Isolate, inner_pointer: usize) -> bool {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) {
            Code::contains(Self::get_code(this).arrow(), isolate, inner_pointer)
        } else {
            HeapObject::address(this as *const HeapObject) <= inner_pointer
                && inner_pointer
                    <= HeapObject::address(this as *const HeapObject)
                        .wrapping_add(HeapObject::size(this as *const HeapObject) as usize)
        }
    }

    /// Returns the kind of the code.
    #[inline]
    pub unsafe fn kind(this: *mut Self) -> CodeKind {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) { Code::kind(Self::get_code(this).arrow()) } else { CodeKind::INTERPRETED_FUNCTION }
    }

    #[inline]
    pub unsafe fn builtin_id(this: *mut Self) -> Builtin {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) { Code::builtin_id(Self::get_code(this).arrow()) } else { builtin::NoBuiltinId }
    }

    #[inline]
    // DCHECK(InstanceTypeChecker::IsCode(map()));
    pub unsafe fn has_instruction_stream(this: *mut Self) -> bool {
        Code::has_instruction_stream(Self::get_code(this).arrow())
    }

    #[inline]
    pub unsafe fn get_code(this: *mut Self) -> Tagged<Code> {
        sbx_cast::<_, _, CastTraitsCode>(trusted_cast_ptr::<TrustedObject, _, Tagged<TrustedObject>, Tagged<Self>>(
            this,
        ))
    }

    #[inline]
    pub unsafe fn get_bytecode_array(this: *mut Self) -> Tagged<BytecodeArray> {
        sbx_cast::<_, _, CastTraitsBytecodeArray>(trusted_cast_ptr::<
            TrustedObject,
            _,
            Tagged<TrustedObject>,
            Tagged<Self>,
        >(this))
    }

    #[inline]
    pub unsafe fn to_union_type(this: *mut Self) -> TaggedUnion<Union<Code, BytecodeArray>> {
        trusted_cast_ptr::<Union<Code, BytecodeArray>, _, _, Tagged<Self>>(this)
    }

    pub unsafe fn source_position(this: *mut Self, isolate: *mut Isolate, offset: i32) -> i32 {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) {
            Code::source_position(Self::get_code(this).arrow(), offset)
        } else {
            BytecodeArray::source_position(Self::get_bytecode_array(this).arrow(), offset)
        }
    }

    pub unsafe fn source_statement_position(this: *mut Self, isolate: *mut Isolate, offset: i32) -> i32 {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) {
            Code::source_statement_position(Self::get_code(this).arrow(), offset)
        } else {
            BytecodeArray::source_statement_position(Self::get_bytecode_array(this).arrow(), offset)
        }
    }

    pub unsafe fn is_context_specialized(this: *mut Self) -> bool {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) { Code::is_context_specialized(Self::get_code(this).arrow()) } else { false }
    }

    pub unsafe fn osr_offset(this: *mut Self) -> BytecodeOffset {
        let map_object = HeapObject::map(this as *const HeapObject);
        if is_code_map(map_object) { Code::osr_offset(Self::get_code(this).arrow()) } else { BytecodeOffset::none() }
    }
}
