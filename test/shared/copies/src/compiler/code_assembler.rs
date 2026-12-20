// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::builtins::copies::src::codegen::tnode::TNode_TransitionArray;
use crate::src::codegen::tnode::TNode_Context;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssembler_CheckedNode_Object_0};
use crate::src::handles::handles::{Handle_Context, Handle_HeapObject};
use crate::src::zone::zone::Zone;

impl CodeAssembler_CheckedNode_Object_0 {
    #[inline]
    pub unsafe fn to_TNode_TransitionArray_TransitionArray(this: *mut Self) -> TNode_TransitionArray {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_TransitionArray::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn HeapConstantNoHole_Context(this: *mut Self, object: Handle_Context) -> TNode_Context {
        Self::UncheckedCast_Context_HeapObject(
            this,
            Self::UntypedHeapConstantNoHole(this, Handle_HeapObject::new_Context(object)),
        )
    }

    #[inline]
    pub unsafe fn Parameter_TransitionArray(this: *mut Self, value: i32, loc: SourceLocation) -> TNode_TransitionArray {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr((message as *mut u8).add(16) as *mut ostream, c"Parameter ".as_ptr()),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr((message as *mut u8).add(16) as *mut ostream, c" at ".as_ptr()),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, string);
            stringstream::str__const(t_1.p(), message);
            string::size(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::AllocateArray_i8_i8_array(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, string);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            )
        };
        CodeAssembler_CheckedNode_Object_0::to_TNode_TransitionArray_TransitionArray(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }
}
