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
use crate::src::builtins::copies::lib::__utility::pair::{pair_MachineType_TNode_IntPtrT, pair_MachineType_TNode_Smi};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_GlobalDictionary, TNode_JSAnyNotSmi, TNode_Name, TNode_NameDictionary, TNode_NumberDictionary,
};
use crate::src::codegen::interface_descriptors::CallInterfaceDescriptor;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_BoolT, TNode_Code, TNode_Context, TNode_FixedArray, TNode_Float32T, TNode_Float64T, TNode_HeapObject,
    TNode_Int32T, TNode_JSAny, TNode_JSArray, TNode_MaybeObject, TNode_Object, TNode_RawPtrT, TNode_Smi, TNode_String_,
    TNode_True, TNode_Uint16T, TNode_Uint32T, TNode_UintPtrT,
};
use crate::src::common::globals::{JSParameterCount, SaveFPRegsMode, StubCallMode, stub_call_mode};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssembler_CheckedNode_Object_0};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__optional::optional::{
    optional_MachineType, optional_TNode_JSDispatchHandleT, optional_TNode_Object,
};
use crate::src::copies::lib::__utility::pair::{pair_MachineType_0b8e, pair_MachineType_Node_ptr};
use crate::src::copies::lib::initializer_list::{initializer_list_Node_ptr, initializer_list_pair_MachineType_Node_ptr};
use crate::src::handles::handles::{Handle_FixedArray, Handle_HeapObject, Handle_JSArray};
use crate::src::wasm::wasm_builtin_list::BuiltinLookup;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::copies::src::handles::handles::Handle_JSAnyNotSmi;
use crate::test_::cctest::test_code_stub_assembler::TestTransitionLookup_Result_;

impl CodeAssembler_CheckedNode_Object_0 {
    #[inline]
    pub unsafe fn to_TNode_GlobalDictionary_GlobalDictionary(this: *mut Self) -> TNode_GlobalDictionary {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_GlobalDictionary::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_NameDictionary_NameDictionary(this: *mut Self) -> TNode_NameDictionary {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_NameDictionary::UncheckedCast((*this).node_)
    }

    #[inline]
    pub unsafe fn to_TNode_NumberDictionary_NumberDictionary(this: *mut Self) -> TNode_NumberDictionary {
        // TODO(olivf): Provide a safe SbxCast like in C++.
        // Trusted objects can only be cast with TrustedCast. But proceed with
        // caution, there is no safety net!
        TNode_NumberDictionary::UncheckedCast((*this).node_)
    }
}

impl CodeAssembler {
    #[inline]
    pub unsafe fn UncheckedCast_BoolT_Uint32T(this: *mut Self, value: TNode_Uint32T) -> TNode_BoolT {
        TNode_BoolT::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_JSArray_HeapObject(this: *mut Self, value: TNode_HeapObject) -> TNode_JSArray {
        TNode_JSArray::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_Object_Smi(this: *mut Self, value: TNode_Smi) -> TNode_Object {
        TNode_Object::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_Uint16T_Uint32T(this: *mut Self, value: TNode_Uint32T) -> TNode_Uint16T {
        TNode_Uint16T::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_Uint32T_Uint32T(this: *mut Self, value: TNode_Uint32T) -> TNode_Uint32T {
        TNode_Uint32T::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_UintPtrT_UintPtrT(this: *mut Self, value: TNode_UintPtrT) -> TNode_UintPtrT {
        TNode_UintPtrT::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn UncheckedCast_JSAnyNotSmi_HeapObject(this: *mut Self, value: TNode_HeapObject) -> TNode_JSAnyNotSmi {
        TNode_JSAnyNotSmi::UncheckedCast(value.to_Node_ptr())
    }

    #[inline]
    pub unsafe fn compiler_SmiConstant_Result__Result__667_7f71c(
        this: *mut Self,
        value: TestTransitionLookup_Result_,
    ) -> TNode_Smi {
        Self::SmiConstant(this, value as i32)
    }

    #[inline]
    pub unsafe fn HeapConstantNoHole_FixedArray(this: *mut Self, object: Handle_FixedArray) -> TNode_FixedArray {
        Self::UncheckedCast_FixedArray_HeapObject(
            this,
            Self::UntypedHeapConstantNoHole(this, Handle_HeapObject::new_FixedArray(object)),
        )
    }

    #[inline]
    pub unsafe fn HeapConstantNoHole_HeapObject(this: *mut Self, object: Handle_HeapObject) -> TNode_HeapObject {
        Self::UncheckedCast_HeapObject_HeapObject(this, Self::UntypedHeapConstantNoHole(this, object))
    }

    #[inline]
    pub unsafe fn HeapConstantNoHole_JSArray(this: *mut Self, object: Handle_JSArray) -> TNode_JSArray {
        Self::UncheckedCast_JSArray_HeapObject(
            this,
            Self::UntypedHeapConstantNoHole(this, Handle_HeapObject::new_JSArray(object)),
        )
    }

    #[inline]
    pub unsafe fn HeapConstantNoHole_JSAnyNotSmi(this: *mut Self, object: Handle_JSAnyNotSmi) -> TNode_JSAnyNotSmi {
        Self::UncheckedCast_JSAnyNotSmi_HeapObject(
            this,
            Self::UntypedHeapConstantNoHole(this, Handle_HeapObject::new_JSAnyNotSmi(object)),
        )
    }

    #[inline]
    pub unsafe fn Parameter_GlobalDictionary(
        this: *mut Self,
        value: i32,
        loc: SourceLocation,
    ) -> TNode_GlobalDictionary {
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
            );
        }
        CodeAssembler_CheckedNode_Object_0::to_TNode_GlobalDictionary_GlobalDictionary(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn Parameter_NameDictionary(this: *mut Self, value: i32, loc: SourceLocation) -> TNode_NameDictionary {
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
            );
        }
        CodeAssembler_CheckedNode_Object_0::to_TNode_NameDictionary_NameDictionary(&mut Self::Cast(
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
    ) -> TNode_NumberDictionary {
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
            );
        }
        CodeAssembler_CheckedNode_Object_0::to_TNode_NumberDictionary_NumberDictionary(&mut Self::Cast(
            this,
            Self::UntypedParameter(this, value),
            message_dup,
        ))
    }

    #[inline]
    pub unsafe fn UncheckedParameter_MaybeObject(this: *mut Self, value: i32) -> TNode_MaybeObject {
        Self::UncheckedCast_MaybeObject(this, Self::UntypedParameter(this, value))
    }

    //
    // If context passed to CallBuiltin is nullptr, it won't be passed to the
    // builtin.
    //
    #[inline]
    pub unsafe fn CallBuiltin_Object_TNode_Float32T(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_Float32T,
    ) -> TNode_Object {
        let mut old_sp = TNode_RawPtrT::new();
        let maybe_needs_switch: bool =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        let call = Self::CallStub_Object_TNode_Float32T(this, &callable.descriptor(), target, context, args);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_TNode_Float64T(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_Float64T,
    ) -> TNode_Object {
        let mut old_sp = TNode_RawPtrT::new();
        let maybe_needs_switch: bool =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        let call = Self::CallStub_Object_TNode_Float64T(this, &callable.descriptor(), target, context, args);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_TNode_Int32T(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_Int32T,
    ) -> TNode_Object {
        let mut old_sp = TNode_RawPtrT::new();
        let maybe_needs_switch: bool =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        let call = Self::CallStub_Object_TNode_Int32T(this, &callable.descriptor(), target, context, args);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_TNode_Object_TNode_Name(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_Object,
        args_4: TNode_Name,
    ) -> TNode_Object {
        let mut old_sp = TNode_RawPtrT::new();
        let maybe_needs_switch: bool =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        let call =
            Self::CallStub_Object_TNode_Object_TNode_Name(this, &callable.descriptor(), target, context, args, args_4);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_TNode_Object_TNode_True(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_Object,
        args_4: TNode_True,
    ) -> TNode_Object {
        let mut old_sp = TNode_RawPtrT::new();
        let maybe_needs_switch: bool =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        let call =
            Self::CallStub_Object_TNode_Object_TNode_True(this, &callable.descriptor(), target, context, args, args_4);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_TNode_Smi(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_Smi,
    ) -> TNode_Object {
        let mut old_sp = TNode_RawPtrT::new();
        let maybe_needs_switch: bool =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        let call = Self::CallStub_Object_TNode_Smi(this, &callable.descriptor(), target, context, args);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn CallBuiltin_Object_TNode_String__TNode_Smi(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_String_,
        args_4: TNode_Smi,
    ) -> TNode_Object {
        let mut old_sp = TNode_RawPtrT::new();
        let maybe_needs_switch: bool =
            BuiltinLookup::IsWasmBuiltinId(Self::builtin(this)) && !BuiltinLookup::IsWasmBuiltinId(id);
        if maybe_needs_switch {
            old_sp = Self::SwitchToTheCentralStackIfNeeded(this);
        }
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        let call =
            Self::CallStub_Object_TNode_String__TNode_Smi(this, &callable.descriptor(), target, context, args, args_4);
        if maybe_needs_switch {
            Self::SwitchFromTheCentralStack(this, old_sp);
        }
        call
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_TNode_Object_TNode_Name(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_Object,
        args_4: TNode_Name,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        Self::TailCallStub_TNode_Object_TNode_Name(this, &callable.descriptor(), target, context, args, args_4);
    }

    #[inline]
    pub unsafe fn TailCallBuiltin_TNode_String__TNode_Smi(
        this: *mut Self,
        id: Builtin,
        context: TNode_Object,
        args: TNode_String_,
        args_4: TNode_Smi,
    ) {
        let callable = Builtins::CallableFor(Self::isolate(this), id);
        let target = Self::HeapConstantNoHole_Code(this, callable.code());
        Self::TailCallStub_TNode_String__TNode_Smi(this, &callable.descriptor(), target, context, args, args_4);
    }

    #[inline]
    pub unsafe fn CallStub_Object_TNode_Float32T(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_Float32T,
    ) -> TNode_Object {
        Self::UncheckedCast_Object(
            this,
            Self::CallStubR_TNode_Float32T(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode_Object::new_Code(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallStub_Object_TNode_Float64T(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_Float64T,
    ) -> TNode_Object {
        Self::UncheckedCast_Object(
            this,
            Self::CallStubR_TNode_Float64T(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode_Object::new_Code(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallStub_Object_TNode_Int32T(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_Int32T,
    ) -> TNode_Object {
        Self::UncheckedCast_Object(
            this,
            Self::CallStubR_TNode_Int32T(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode_Object::new_Code(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallStub_Object_TNode_Object_TNode_Name(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_Object,
        args_5: TNode_Name,
    ) -> TNode_Object {
        Self::UncheckedCast_Object(
            this,
            Self::CallStubR_TNode_Object_TNode_Name(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode_Object::new_Code(target),
                context,
                args,
                args_5,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallStub_Object_TNode_Object_TNode_True(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_Object,
        args_5: TNode_True,
    ) -> TNode_Object {
        Self::UncheckedCast_Object(
            this,
            Self::CallStubR_TNode_Object_TNode_True(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode_Object::new_Code(target),
                context,
                args,
                args_5,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallStub_Object_TNode_Smi(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_Smi,
    ) -> TNode_Object {
        Self::UncheckedCast_Object(
            this,
            Self::CallStubR_TNode_Smi(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode_Object::new_Code(target),
                context,
                args,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallStub_Object_TNode_String__TNode_Smi(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_String_,
        args_5: TNode_Smi,
    ) -> TNode_Object {
        Self::UncheckedCast_Object(
            this,
            Self::CallStubR_TNode_String__TNode_Smi(
                this,
                stub_call_mode::kCallCodeObject,
                descriptor,
                TNode_Object::new_Code(target),
                context,
                args,
                args_5,
            ),
        )
    }

    #[inline]
    pub unsafe fn TailCallStub_TNode_Object_TNode_Name(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_Object,
        args_5: TNode_Name,
    ) {
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr(), args_5.to_Node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        );
    }

    #[inline]
    pub unsafe fn TailCallStub_TNode_String__TNode_Smi(
        this: *mut Self,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Code,
        context: TNode_Object,
        args: TNode_String_,
        args_5: TNode_Smi,
    ) {
        Self::TailCallStubImpl(
            this,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr(), args_5.to_Node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        );
    }

    // LINT.IfChange
    // Call the given JavaScript callable through one of the JS Call builtins.
    #[inline]
    pub unsafe fn CallJS_TNode_Smi_b81b(
        this: *mut Self,
        builtin: Builtin,
        context: TNode_Context,
        function: TNode_Object,
        receiver: TNode_JSAny,
        args: TNode_Smi,
        args_6: TNode_Smi,
        args_7: TNode_Smi,
        args_8: TNode_Smi,
    ) -> TNode_JSAny {
        let callable = Builtins::CallableFor(Self::isolate(this), builtin);
        let argc = JSParameterCount(4);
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
                    __begin_: &[
                        receiver.to_Node_ptr(),
                        args.to_Node_ptr(),
                        args_6.to_Node_ptr(),
                        args_7.to_Node_ptr(),
                        args_8.to_Node_ptr(),
                    ] as *const [*mut Node; 5] as *const *mut Node,
                    __size_: 5,
                },
            ),
            rt::EMPTY.as_ptr(),
        ))
    }

    // Call to a C function.
    #[inline]
    pub unsafe fn CallCFunction_b990(
        this: *mut Self,
        function: *mut Node,
        return_type: optional_MachineType,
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
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_4),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_5),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_6),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_7),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_8),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_9),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_10),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_11),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_IntPtrT_0(cargs_12),
                ] as *const [pair_MachineType_Node_ptr; 10]
                    as *const pair_MachineType_Node_ptr,
                __size_: 10,
            },
        )
    }

    // Call to a C function, while saving/restoring caller registers.
    #[inline]
    pub unsafe fn CallCFunctionWithCallerSavedRegisters_1fa9(
        this: *mut Self,
        function: *mut Node,
        return_type: MachineType,
        mode: SaveFPRegsMode,
        cargs: pair_MachineType_0b8e,
        cargs_5: pair_MachineType_TNode_Smi,
        cargs_6: pair_MachineType_TNode_Smi,
    ) -> *mut Node {
        Self::CallCFunctionWithCallerSavedRegisters(
            this,
            function,
            return_type,
            mode,
            initializer_list_pair_MachineType_Node_ptr {
                __begin_: &[
                    pair_MachineType_Node_ptr::new_MachineType_9a0e(cargs),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_Smi_0(cargs_5),
                    pair_MachineType_Node_ptr::new_MachineType_TNode_Smi_0(cargs_6),
                ] as *const [pair_MachineType_Node_ptr; 3]
                    as *const pair_MachineType_Node_ptr,
                __size_: 3,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Float32T(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        args: TNode_Float32T,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Float64T(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        args: TNode_Float64T,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Int32T(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        args: TNode_Int32T,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Object_TNode_Name(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        args: TNode_Object,
        args_6: TNode_Name,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr(), args_6.to_Node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Object_TNode_True(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        args: TNode_Object,
        args_6: TNode_True,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr(), args_6.to_Node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_Smi(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        args: TNode_Smi,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr()] as *const [*mut Node; 1] as *const *mut Node,
                __size_: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn CallStubR_TNode_String__TNode_Smi(
        this: *mut Self,
        call_mode: StubCallMode,
        descriptor: *const CallInterfaceDescriptor,
        target: TNode_Object,
        context: TNode_Object,
        args: TNode_String_,
        args_6: TNode_Smi,
    ) -> *mut Node {
        Self::CallStubRImpl(
            this,
            call_mode,
            descriptor,
            target,
            context,
            initializer_list_Node_ptr {
                __begin_: &[args.to_Node_ptr(), args_6.to_Node_ptr()] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        )
    }
}
