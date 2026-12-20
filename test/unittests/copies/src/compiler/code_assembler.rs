// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/code-assembler.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::copies::src::codegen::tnode::TNode_SwissNameDictionary;
use crate::src::builtins::copies::src::compiler::code_assembler::TypedCodeAssemblerVariable_SwissNameDictionary;
use crate::src::codegen::tnode::{TNode_0ae0, TNode_Context, TNode_JSAny, TNode_Object, TNode_Smi};
use crate::src::common::globals::JSParameterCount;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerVariable, CodeAssembler_CheckedNode_Object_0};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__optional::optional::{optional_TNode_JSDispatchHandleT, optional_TNode_Object};
use crate::src::copies::lib::initializer_list::initializer_list_Node_ptr;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::codegen::tnode::PhiMachineRepresentationOf_SwissNameDictionary;

impl CodeAssembler_CheckedNode_Object_0 {
    #[inline]
    pub unsafe fn to_TNode_SwissNameDictionary_SwissNameDictionary(this: *mut Self) -> TNode_SwissNameDictionary {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_SwissNameDictionary::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn Parameter_SwissNameDictionary(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode_SwissNameDictionary {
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
        CodeAssembler_CheckedNode_Object_0::to_TNode_SwissNameDictionary_SwissNameDictionary(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn UncheckedParameter_f608(this: *mut Self, value: i32) -> TNode_0ae0 {
        Self::UncheckedCast_783e(this, Self::UntypedParameter(this, value))
    }

    // LINT.IfChange
    // Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn CallJS_TNode_Smi_TNode_Smi(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        function: TNode_Object,
        receiver: TNode_JSAny,
        args: TNode_Smi,
        args_6: TNode_Smi,
    ) -> TNode_JSAny {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(2);
        let arity = Self::Int32Constant(this, argc);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        CodeAssembler_CheckedNode_Object_0::to_TNode_JSAny_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode_Object::new_Code(target),
                TNode_Object::new_Context(context),
                function,
                optional_TNode_Object::new_nullopt_t(nullopt),
                arity,
                optional_TNode_JSDispatchHandleT::new(nullopt),
                initializer_list_Node_ptr {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr(), args_6.to_Node_ptr()]
                        as *const [*mut Node; 3] as *const *mut Node,
                    __size_: 3,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    #[inline]
    pub unsafe fn CallJS_TNode_Smi(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        function: TNode_Object,
        receiver: TNode_JSAny,
        args: TNode_Smi,
    ) -> TNode_JSAny {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(1);
        let arity = Self::Int32Constant(this, argc);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        CodeAssembler_CheckedNode_Object_0::to_TNode_JSAny_JSAny(&mut Self::Cast(
            this,
            Self::CallJSStubImpl(
                this,
                &callable.descriptor(),
                TNode_Object::new_Code(target),
                TNode_Object::new_Context(context),
                function,
                optional_TNode_Object::new_nullopt_t(nullopt),
                arity,
                optional_TNode_JSDispatchHandleT::new(nullopt),
                initializer_list_Node_ptr {
                    __begin_: &[receiver.to_Node_ptr(), args.to_Node_ptr()] as *const [*mut Node; 2]
                        as *const *mut Node,
                    __size_: 2,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }
}

impl rt::Destroy for TypedCodeAssemblerVariable_SwissNameDictionary {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypedCodeAssemblerVariable_SwissNameDictionary) {
        TypedCodeAssemblerVariable_SwissNameDictionary::dtor(this)
    }
}

impl TypedCodeAssemblerVariable_SwissNameDictionary {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeAssemblerVariable::dtor(this as *mut CodeAssemblerVariable); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, initial_value: TNode_SwissNameDictionary, assembler: *mut CodeAssembler) {
        CodeAssemblerVariable::ctor_Node_ptr(
            this as *mut CodeAssemblerVariable,
            assembler,
            PhiMachineRepresentationOf_SwissNameDictionary,
            initial_value.to_Node_ptr(),
        );
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> TNode_SwissNameDictionary {
        TNode_SwissNameDictionary::UncheckedCast(CodeAssemblerVariable::value(this as *const CodeAssemblerVariable))
    }
}
