// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{pair, pair_MachineType_TNode_IntPtrT};
use crate::lib::initializer_list::initializer_list_pair_MachineType_Node_ptr;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssembler_CheckedNode};
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle;
use crate::src::objects::dictionary::{GlobalDictionary, NameDictionary, NumberDictionary};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl CodeAssembler {
    #[inline]
    pub unsafe fn HeapConstantNoHole_HeapObject(this: *mut Self, object: Handle<HeapObject>) -> TNode<HeapObject> {
        Self::UncheckedCast::<HeapObject, HeapObject>(this, Self::UntypedHeapConstantNoHole(this, object))
    }

    #[inline]
    pub unsafe fn Parameter_GlobalDictionary(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<GlobalDictionary> {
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
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_GlobalDictionary(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_NameDictionary(this: *mut Self, value: i32, loc: SourceLocation) -> TNode<NameDictionary> {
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
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_NameDictionary(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_NumberDictionary(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode<NumberDictionary> {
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
        <CodeAssembler_CheckedNode<Object, false>>::to_TNode_NumberDictionary(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    /// Call to a C function.
    #[inline]
    pub unsafe fn CallCFunction_b990(
        this: *mut Self,
        function: *mut Node,
        return_type: __Cr_optional_15d95<MachineType>,
        cargs: pair_MachineType_TNode_IntPtrT,
        cargs_4: pair_MachineType_TNode_IntPtrT,
        cargs_5: pair_MachineType_TNode_IntPtrT,
        cargs_6: pair_MachineType_TNode_IntPtrT,
        cargs_7: pair_MachineType_TNode_IntPtrT,
        cargs_8: pair_MachineType_TNode_IntPtrT,
        cargs_9: pair_MachineType_TNode_IntPtrT,
        cargs_10: pair_MachineType_TNode_IntPtrT,
        cargs_11: pair_MachineType_TNode_IntPtrT,
        cargs_12: pair_MachineType_TNode_IntPtrT,
    ) -> *mut Node {
        Self::CallCFunction_initializer_list_pair_MachineType_Node_ptr(
            this,
            function,
            return_type,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_4),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_5),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_6),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_7),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_8),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_9),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_10),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_11),
                    pair::<MachineType, *mut Node>::__Cr_new_T_177_11f2f::<IntPtrT>(cargs_12),
                ] as *const [pair<MachineType, *mut Node>; 10]
                    as *const pair<MachineType, *mut Node>,
                __size_: 10,
            },
        )
    }
}
