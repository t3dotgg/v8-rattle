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
use rt::{Place as _, Ptr, Text as _};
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

rt::derives!(AbstractCode, base: HeapObject);

#[inline]
pub unsafe fn eq(lhs: Tagged<AbstractCode>, rhs: Tagged<AbstractCode>) -> bool {
    lhs.base.base.ptr() == rhs.base.base.ptr()
}

impl AbstractCode {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn instruction_size(&self) -> i32 {
        let map_object = self.map();
        if is_code_map(map_object) { self.get_code().instruction_size() } else { self.get_bytecode_array().length() }
    }

    /// Return the source position table for interpreter code.
    #[inline]
    pub unsafe fn source_position_table(
        &self,
        isolate: Ptr<Isolate>,
        sfi: Tagged<SharedFunctionInfo>,
    ) -> Tagged<TrustedByteArray> {
        let map_object = self.map();
        if is_code_map(map_object) {
            self.get_code().source_position_table_with_isolate(isolate, sfi)
        } else {
            self.get_bytecode_array().source_position_table()
        }
    }

    /// Returns the size of instructions and the metadata.
    #[inline]
    pub unsafe fn size_including_metadata(&self) -> i32 {
        let map_object = self.map();
        if is_code_map(map_object) {
            self.get_code().size_including_metadata()
        } else {
            self.get_bytecode_array().size_including_metadata()
        }
    }

    #[inline]
    pub unsafe fn instruction_start(&self) -> usize {
        let map_object = self.map();
        if is_code_map(map_object) {
            self.get_code().instruction_start()
        } else {
            self.get_bytecode_array().get_first_bytecode_address()
        }
    }

    #[inline]
    pub unsafe fn instruction_end(&self) -> usize {
        let map_object = self.map();
        if is_code_map(map_object) {
            self.get_code().instruction_end()
        } else {
            rt::dcheck!(is_bytecode_array_map(map_object));
            let bytecode_array = self.get_bytecode_array();
            bytecode_array.get_first_bytecode_address().wrapping_add(bytecode_array.length() as usize)
        }
    }

    /// Returns true if pc is inside this object's instructions.
    #[inline]
    pub unsafe fn contains(&self, isolate: Ptr<Isolate>, inner_pointer: usize) -> bool {
        let map_object = self.map();
        if is_code_map(map_object) {
            self.get_code().contains(isolate, inner_pointer)
        } else {
            self.address() <= inner_pointer && inner_pointer <= self.address().wrapping_add(self.size() as usize)
        }
    }

    /// Returns the kind of the code.
    #[inline]
    pub unsafe fn kind(&self) -> CodeKind {
        let map_object = self.map();
        if is_code_map(map_object) { self.get_code().kind() } else { CodeKind::INTERPRETED_FUNCTION }
    }

    #[inline]
    pub unsafe fn builtin_id(&self) -> Builtin {
        let map_object = self.map();
        if is_code_map(map_object) { self.get_code().builtin_id() } else { builtin::NoBuiltinId }
    }

    #[inline]
    // DCHECK(InstanceTypeChecker::IsCode(map()));
    pub unsafe fn has_instruction_stream(&self) -> bool { self.get_code().has_instruction_stream() }

    #[inline]
    pub unsafe fn get_code(&self) -> Tagged<Code> {
        sbx_cast::<_, _, CastTraitsCode>(trusted_cast_ptr::<TrustedObject, _, Tagged<TrustedObject>, Tagged<Self>>(
            self.p(),
        ))
    }

    #[inline]
    pub unsafe fn get_bytecode_array(&self) -> Tagged<BytecodeArray> {
        sbx_cast::<_, _, CastTraitsBytecodeArray>(trusted_cast_ptr::<
            TrustedObject,
            _,
            Tagged<TrustedObject>,
            Tagged<Self>,
        >(self.p()))
    }

    #[inline]
    pub unsafe fn to_union_type(&self) -> TaggedUnion<Union<Code, BytecodeArray>> {
        trusted_cast_ptr::<Union<Code, BytecodeArray>, _, _, Tagged<Self>>(self.p())
    }

    pub unsafe fn source_position(&self, isolate: Ptr<Isolate>, offset: i32) -> i32 {
        let map_object = self.map();
        if is_code_map(map_object) {
            self.get_code().source_position(offset)
        } else {
            self.get_bytecode_array().source_position(offset)
        }
    }

    pub unsafe fn source_statement_position(&self, isolate: Ptr<Isolate>, offset: i32) -> i32 {
        let map_object = self.map();
        if is_code_map(map_object) {
            self.get_code().source_statement_position(offset)
        } else {
            self.get_bytecode_array().source_statement_position(offset)
        }
    }

    pub unsafe fn is_context_specialized(&self) -> bool {
        let map_object = self.map();
        if is_code_map(map_object) { self.get_code().is_context_specialized() } else { false }
    }

    pub unsafe fn osr_offset(&self) -> BytecodeOffset {
        let map_object = self.map();
        if is_code_map(map_object) { self.get_code().osr_offset() } else { BytecodeOffset::none() }
    }
}
