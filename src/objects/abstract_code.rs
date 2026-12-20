// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/abstract-code-inl.h, src/objects/abstract-code.cc, src/objects/abstract-code.h

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::src::builtins::builtins::Builtin;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    SbxCast_BytecodeArray_3dec, SbxCast_Code_TrustedObject_Tagged, TrustedCast_TrustedObject_AbstractCode,
    TrustedCast_be84,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instance_type::IsCode;
use crate::src::objects::tagged::{
    Tagged_AbstractCode, Tagged_BytecodeArray, Tagged_Code, Tagged_SharedFunctionInfo, Tagged_TrustedByteArray,
    Tagged_Union_Code_BytecodeArray,
};
use crate::src::utils::utils::BytecodeOffset;

impl AbstractCode {
    #[inline]
    pub unsafe fn InstructionSize(this: *mut Self) -> i32 {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) {
            Code::instruction_size(Self::GetCode(this).op_arrow())
        } else {
            BytecodeArray::length(Self::GetBytecodeArray(this).op_arrow())
        }
    }

    #[inline]
    pub unsafe fn SourcePositionTable(
        this: *mut Self,
        isolate: *mut Isolate,
        sfi: Tagged_SharedFunctionInfo,
    ) -> Tagged_TrustedByteArray {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) {
            Code::SourcePositionTable(Self::GetCode(this).op_arrow(), isolate, sfi)
        } else {
            BytecodeArray::SourcePositionTable(Self::GetBytecodeArray(this).op_arrow())
        }
    }

    #[inline]
    pub unsafe fn SizeIncludingMetadata(this: *mut Self) -> i32 {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) {
            Code::SizeIncludingMetadata(Self::GetCode(this).op_arrow())
        } else {
            BytecodeArray::SizeIncludingMetadata(Self::GetBytecodeArray(this).op_arrow())
        }
    }

    #[inline]
    pub unsafe fn InstructionStart(this: *mut Self) -> usize {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) {
            Code::instruction_start(Self::GetCode(this).op_arrow())
        } else {
            BytecodeArray::GetFirstBytecodeAddress(Self::GetBytecodeArray(this).op_arrow())
        }
    }

    #[inline]
    pub unsafe fn InstructionEnd(this: *mut Self) -> usize {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) {
            Code::instruction_end(Self::GetCode(this).op_arrow())
        } else {
            let bytecode_array = Self::GetBytecodeArray(this);
            BytecodeArray::GetFirstBytecodeAddress(bytecode_array.op_arrow())
                .wrapping_add(BytecodeArray::length(bytecode_array.op_arrow()) as usize)
        }
    }

    #[inline]
    pub unsafe fn contains(this: *mut Self, isolate: *mut Isolate, inner_pointer: usize) -> bool {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) {
            Code::contains(Self::GetCode(this).op_arrow(), isolate, inner_pointer)
        } else {
            HeapObject::address(this as *const HeapObject) <= inner_pointer
                && inner_pointer
                    <= HeapObject::address(this as *const HeapObject)
                        .wrapping_add(HeapObject::Size(this as *const HeapObject) as usize)
        }
    }

    #[inline]
    pub unsafe fn kind(this: *mut Self) -> CodeKind {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) { Code::kind(Self::GetCode(this).op_arrow()) } else { code_kind::INTERPRETED_FUNCTION }
    }

    #[inline]
    pub unsafe fn builtin_id(this: *mut Self) -> Builtin {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) { Code::builtin_id(Self::GetCode(this).op_arrow()) } else { builtin::NoBuiltinId }
    }

    #[inline]
    pub unsafe fn has_instruction_stream(this: *mut Self) -> bool {
        Code::has_instruction_stream(Self::GetCode(this).op_arrow())
    }

    #[inline]
    pub unsafe fn GetCode(this: *mut Self) -> Tagged_Code {
        SbxCast_Code_TrustedObject_Tagged(
            TrustedCast_TrustedObject_AbstractCode(this),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetBytecodeArray(this: *mut Self) -> Tagged_BytecodeArray {
        SbxCast_BytecodeArray_3dec(TrustedCast_TrustedObject_AbstractCode(this), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ToUnionType(this: *mut Self) -> Tagged_Union_Code_BytecodeArray { TrustedCast_be84(this) }

    pub unsafe fn SourcePosition(this: *mut Self, isolate: *mut Isolate, offset: i32) -> i32 {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) {
            Code::SourcePosition(Self::GetCode(this).op_arrow(), offset)
        } else {
            BytecodeArray::SourcePosition(Self::GetBytecodeArray(this).op_arrow(), offset)
        }
    }

    pub unsafe fn SourceStatementPosition(this: *mut Self, isolate: *mut Isolate, offset: i32) -> i32 {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) {
            Code::SourceStatementPosition(Self::GetCode(this).op_arrow(), offset)
        } else {
            BytecodeArray::SourceStatementPosition(Self::GetBytecodeArray(this).op_arrow(), offset)
        }
    }

    pub unsafe fn is_context_specialized(this: *mut Self) -> bool {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) { Code::is_context_specialized(Self::GetCode(this).op_arrow()) } else { false }
    }

    pub unsafe fn osr_offset(this: *mut Self) -> BytecodeOffset {
        let map_object = HeapObject::map(this as *const HeapObject);
        if IsCode(map_object) { Code::osr_offset(Self::GetCode(this).op_arrow()) } else { BytecodeOffset::None_() }
    }
}

// AbstractCode is a helper wrapper around {Code|BytecodeArray}.
// TODO(jgruber): Consider removing this wrapper as it's mainly used for
// profiling. Perhaps methods should be specialized instead of this wrapper
// class?
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractCode {
    pub base: HeapObject,
}

#[inline]
pub unsafe fn op_eq(lhs: Tagged_AbstractCode, rhs: Tagged_AbstractCode) -> bool {
    lhs.base.base.ptr() == rhs.base.base.ptr()
}
