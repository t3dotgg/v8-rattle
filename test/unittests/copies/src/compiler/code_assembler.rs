// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssembler_CheckedNode};
use crate::src::objects::objects::Object;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl CodeAssembler_CheckedNode<Object, false> {
    #[inline]
    pub unsafe fn to_TNode_SwissNameDictionary_SwissNameDictionary(this: *mut Self) -> TNode<SwissNameDictionary> {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode::<SwissNameDictionary>::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn Parameter_SwissNameDictionary(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<SwissNameDictionary> {
        rt::local!(message, stringstream);
        stringstream::ctor(message);
        let _message = rt::guard(message);
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"Parameter ".as_ptr(),
            ),
            value,
        );
        if loc.to_bool() {
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            (message as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c" at ".as_ptr(),
                        ),
                        loc.FileName(),
                    ),
                    c":".as_ptr(),
                ),
                loc.Line(),
            );
        }
        let buf_size: usize = {
            rt::temp!(t_1, basic_string<i8>);
            stringstream::str__const(t_1.p(), message);
            <basic_string<i8>>::__Cr_size_const_a6eef(t_1.live()).wrapping_add(1)
        };
        let message_dup = Zone::internal_AllocateArray_usize_115_61ec7::<i8>(Self::zone(this), buf_size);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::snprintf(
                message_dup,
                buf_size,
                c"%s".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    stringstream::str__const(t_2.p(), message);
                    t_2.live()
                })),
            );
        }
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_SwissNameDictionary_SwissNameDictionary(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }
}
