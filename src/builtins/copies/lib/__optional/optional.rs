//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::gen_::torque_generated::csa_types::TorqueStructArguments;
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__optional::common::__Cr___throw_bad_optional_access_57131;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::src::builtins::copies::lib::__memory::construct_at::{
    __construct_at_8ee1, __construct_at_TNode_BoolT_88d7, __construct_at_TNode_Float64T_fe54,
    __construct_at_TNode_IntPtrT_0975, __construct_at_TNode_IntPtrT_6fdd, __construct_at_TNode_Object_e4d9,
    __construct_at_TNode_Smi_042e, __construct_at_TNode_Smi_ec2c,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_AllocationSite, TNode_FeedbackVector, TNode_InternalizedString, TNode_JSReceiver, TNode_Name,
    TNode_NativeContext, TNode_ReadOnly_Undefined, TNode_Union_FeedbackVector_Undefined, TNode_b447,
};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    CodeAssembler_CheckedNode_HeapObject_1, CodeAssembler_CheckedNode_JSAnyNotSmi_1, CodeAssembler_CheckedNode_Object_1,
};
use crate::src::builtins::torque_runtime::Function;
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, PrototypeCheckAssembler_DescriptorIndexNameValue};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_BoolT, TNode_FixedArray, TNode_Float64T, TNode_HeapObject, TNode_Int32T, TNode_IntPtrT, TNode_JSAny,
    TNode_JSDispatchHandleT, TNode_JSObject, TNode_Map, TNode_Number, TNode_Object, TNode_Smi, TNode_String_,
    TNode_Uint32T, TNode_UintPtrT,
};
use crate::src::compiler::turboshaft::phase::BuiltinComponent;
use crate::src::copies::lib::__optional::optional::{
    __optional_copy_assign_base_MachineType_1, __optional_copy_assign_base_TNode_JSDispatchHandleT_1,
    __optional_copy_assign_base_TNode_Object_1, __optional_copy_assign_base_isize_1,
    __optional_copy_base_MachineType_1, __optional_copy_base_TNode_JSDispatchHandleT_1,
    __optional_copy_base_TNode_Object_1, __optional_copy_base_isize_1, __optional_destruct_base_MachineType_1,
    __optional_destruct_base_TNode_JSDispatchHandleT_1, __optional_destruct_base_TNode_Object_1,
    __optional_destruct_base_isize_1, __optional_move_assign_base_MachineType_1,
    __optional_move_assign_base_RootIndex_1, __optional_move_assign_base_TNode_JSDispatchHandleT_1,
    __optional_move_assign_base_TNode_Object_1, __optional_move_assign_base_isize_1,
    __optional_move_base_MachineType_1, __optional_move_base_TNode_JSDispatchHandleT_1,
    __optional_move_base_TNode_Object_1, __optional_move_base_isize_1, __optional_storage_base_BuiltinComponent,
    __optional_storage_base_BytecodeHandlerData, __optional_storage_base_MachineType,
    __optional_storage_base_RootIndex, __optional_storage_base_TNode_JSDispatchHandleT,
    __optional_storage_base_TNode_Object, __optional_storage_base_isize, optional_BuiltinComponent,
    optional_BytecodeHandlerData, optional_MachineType, optional_RootIndex, optional_TNode_JSDispatchHandleT,
    optional_TNode_Object, optional_isize,
};
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::roots::roots::RootIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_CodeStubArguments_1 {
    pub __val_: CodeStubArguments,
    pub __engaged_: bool,
}

impl __optional_destruct_base_CodeStubArguments_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_DescriptorIndexNameValue_1 {
    pub __val_: PrototypeCheckAssembler_DescriptorIndexNameValue,
    pub __engaged_: bool,
}

impl __optional_destruct_base_DescriptorIndexNameValue_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_AllocationSite_1 {
    pub __val_: TNode_AllocationSite,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_AllocationSite_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_BoolT_1 {
    pub __val_: TNode_BoolT,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_BoolT_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_FixedArray_1 {
    pub __val_: TNode_FixedArray,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_FixedArray_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_Float64T_1 {
    pub __val_: TNode_Float64T,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_Float64T_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_HeapObject_1 {
    pub __val_: TNode_HeapObject,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_HeapObject_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_Int32T_1 {
    pub __val_: TNode_Int32T,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_Int32T_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_IntPtrT_1 {
    pub __val_: TNode_IntPtrT,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_IntPtrT_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_JSReceiver_1 {
    pub __val_: TNode_JSReceiver,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_JSReceiver_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_Map_1 {
    pub __val_: TNode_Map,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_Map_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_NativeContext_1 {
    pub __val_: TNode_NativeContext,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_NativeContext_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_Smi_1 {
    pub __val_: TNode_Smi,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_Smi_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_Uint32T_1 {
    pub __val_: TNode_Uint32T,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_Uint32T_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_UintPtrT_1 {
    pub __val_: TNode_UintPtrT,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_UintPtrT_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TNode_JSAny_1 {
    pub __val_: TNode_JSAny,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TNode_JSAny_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_CodeStubArguments_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(CodeStubArguments), __engaged_: false } }
}

impl __optional_destruct_base_MachineType_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(MachineType), __engaged_: false } }
}

impl __optional_destruct_base_DescriptorIndexNameValue_1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __val_: rt::room!(PrototypeCheckAssembler_DescriptorIndexNameValue), __engaged_: false }
    }
}

impl __optional_destruct_base_TNode_AllocationSite_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_AllocationSite), __engaged_: false } }
}

impl __optional_destruct_base_TNode_BoolT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_BoolT), __engaged_: false } }
}

impl __optional_destruct_base_TNode_FixedArray_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_FixedArray), __engaged_: false } }
}

impl __optional_destruct_base_TNode_Float64T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_Float64T), __engaged_: false } }
}

impl __optional_destruct_base_TNode_HeapObject_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_HeapObject), __engaged_: false } }
}

impl __optional_destruct_base_TNode_Int32T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_Int32T), __engaged_: false } }
}

impl __optional_destruct_base_TNode_IntPtrT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_IntPtrT), __engaged_: false } }
}

impl __optional_destruct_base_TNode_JSDispatchHandleT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_JSDispatchHandleT), __engaged_: false } }
}

impl __optional_destruct_base_TNode_JSReceiver_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_JSReceiver), __engaged_: false } }
}

impl __optional_destruct_base_TNode_Map_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_Map), __engaged_: false } }
}

impl __optional_destruct_base_TNode_NativeContext_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_NativeContext), __engaged_: false } }
}

impl __optional_destruct_base_TNode_Object_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_Object), __engaged_: false } }
}

impl __optional_destruct_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_Smi), __engaged_: false } }
}

impl __optional_destruct_base_TNode_Uint32T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_Uint32T), __engaged_: false } }
}

impl __optional_destruct_base_TNode_UintPtrT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_UintPtrT), __engaged_: false } }
}

impl __optional_destruct_base_TNode_JSAny_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TNode_JSAny), __engaged_: false } }
}

impl __optional_destruct_base_isize_1 {
    #[inline]
    pub unsafe fn new_usize(p1: in_place_t, __args: usize) -> Self {
        Self { __val_: __args as isize, __engaged_: true }
    }
}

impl __optional_destruct_base_DescriptorIndexNameValue_1 {
    #[inline]
    pub unsafe fn new_DescriptorIndexNameValue_ref(
        p1: in_place_t,
        __args: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_DescriptorIndexNameValue(
        p1: in_place_t,
        __args: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_AllocationSite_1 {
    #[inline]
    pub unsafe fn new_TNode_AllocationSite_ref(p1: in_place_t, __args: TNode_AllocationSite) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_AllocationSite(p1: in_place_t, __args: TNode_AllocationSite) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_CheckedNode_HeapObject_1(
        p1: in_place_t,
        __args: *mut CodeAssembler_CheckedNode_HeapObject_1,
    ) -> Self {
        Self {
            __val_: CodeAssembler_CheckedNode_HeapObject_1::to_TNode_AllocationSite_AllocationSite(__args),
            __engaged_: true,
        }
    }
}

impl __optional_destruct_base_TNode_FixedArray_1 {
    #[inline]
    pub unsafe fn new_TNode_FixedArray_ref(p1: in_place_t, __args: TNode_FixedArray) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_FixedArray(p1: in_place_t, __args: TNode_FixedArray) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_Float64T_1 {
    #[inline]
    pub unsafe fn new_TNode_Float64T_ref(p1: in_place_t, __args: TNode_Float64T) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_HeapObject_1 {
    #[inline]
    pub unsafe fn new_TNode_FeedbackVector_ref(p1: in_place_t, __args: TNode_FeedbackVector) -> Self {
        Self { __val_: TNode_HeapObject::new_FeedbackVector(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_FixedArray_ref(p1: in_place_t, __args: TNode_FixedArray) -> Self {
        Self { __val_: TNode_HeapObject::new_FixedArray(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_HeapObject_ref(p1: in_place_t, __args: TNode_HeapObject) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_HeapObject(p1: in_place_t, __args: TNode_HeapObject) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_3fc5(p1: in_place_t, __args: TNode_Union_FeedbackVector_Undefined) -> Self {
        Self { __val_: TNode_HeapObject::new_Union_FeedbackVector_Undefined(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_115c(p1: in_place_t, __args: TNode_b447) -> Self {
        Self { __val_: TNode_HeapObject::new_3379(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_Int32T_1 {
    #[inline]
    pub unsafe fn new_TNode_Int32T_ref(p1: in_place_t, __args: TNode_Int32T) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_Int32T(p1: in_place_t, __args: TNode_Int32T) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_IntPtrT_1 {
    #[inline]
    pub unsafe fn __Cr_new_TNode_IntPtrT_ref_in_place_t_TNode_IntPtrT_ref_132_0ec12(
        p1: in_place_t,
        __args: TNode_IntPtrT,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_TNode_IntPtrT_ref_in_place_t_TNode_IntPtrT_ref_132_befc1(
        p1: in_place_t,
        __args: TNode_IntPtrT,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_IntPtrT(p1: in_place_t, __args: TNode_IntPtrT) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_JSDispatchHandleT_1 {
    #[inline]
    pub unsafe fn new_TNode_JSDispatchHandleT_ref(p1: in_place_t, __args: TNode_JSDispatchHandleT) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_JSReceiver_1 {
    #[inline]
    pub unsafe fn new_TNode_JSObject_ref(p1: in_place_t, __args: TNode_JSObject) -> Self {
        Self { __val_: TNode_JSReceiver::new_JSObject(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_JSReceiver_ref(p1: in_place_t, __args: TNode_JSReceiver) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_CheckedNode_Object_1(p1: in_place_t, __args: *mut CodeAssembler_CheckedNode_Object_1) -> Self {
        Self { __val_: CodeAssembler_CheckedNode_Object_1::to_TNode_JSReceiver_JSReceiver(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_CheckedNode_JSAnyNotSmi_1(
        p1: in_place_t,
        __args: *mut CodeAssembler_CheckedNode_JSAnyNotSmi_1,
    ) -> Self {
        Self {
            __val_: CodeAssembler_CheckedNode_JSAnyNotSmi_1::to_TNode_JSReceiver_JSReceiver(__args),
            __engaged_: true,
        }
    }
}

impl __optional_destruct_base_TNode_Map_1 {
    #[inline]
    pub unsafe fn new_TNode_Map_ref(p1: in_place_t, __args: TNode_Map) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_Map(p1: in_place_t, __args: TNode_Map) -> Self { Self { __val_: __args, __engaged_: true } }
}

impl __optional_destruct_base_TNode_NativeContext_1 {
    #[inline]
    pub unsafe fn __Cr_new_TNode_NativeContext_ref_in_place_t_TNode_NativeContext_ref_132_1e781(
        p1: in_place_t,
        __args: TNode_NativeContext,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_TNode_NativeContext_ref_in_place_t_TNode_NativeContext_ref_132_dc28f(
        p1: in_place_t,
        __args: TNode_NativeContext,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_Object_1 {
    #[inline]
    pub unsafe fn __Cr_new_TNode_Object_ref_in_place_t_TNode_Object_ref_132_8d1bb(
        p1: in_place_t,
        __args: TNode_Object,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_InternalizedString(p1: in_place_t, __args: TNode_InternalizedString) -> Self {
        Self { __val_: TNode_Object::new_InternalizedString(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_Name_ref(p1: in_place_t, __args: TNode_Name) -> Self {
        Self { __val_: TNode_Object::new_Name(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_TNode_Object_ref_in_place_t_TNode_Object_ref_132_03e5d(
        p1: in_place_t,
        __args: TNode_Object,
    ) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_Object(p1: in_place_t, __args: TNode_Object) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_ReadOnly_Undefined(p1: in_place_t, __args: TNode_ReadOnly_Undefined) -> Self {
        Self { __val_: TNode_Object::new_ReadOnly_Undefined(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_String__ref(p1: in_place_t, __args: TNode_String_) -> Self {
        Self { __val_: TNode_Object::new_String_(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_String_(p1: in_place_t, __args: TNode_String_) -> Self {
        Self { __val_: TNode_Object::new_String_(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_JSAny_ref(p1: in_place_t, __args: TNode_JSAny) -> Self {
        Self { __val_: TNode_Object::new_JSAny(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_JSAny(p1: in_place_t, __args: TNode_JSAny) -> Self {
        Self { __val_: TNode_Object::new_JSAny(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_Number(p1: in_place_t, __args: TNode_Number) -> Self {
        Self { __val_: TNode_Object::new_Number(__args), __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn new_TNode_Smi_ref(p1: in_place_t, __args: TNode_Smi) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_Uint32T_1 {
    #[inline]
    pub unsafe fn new_TNode_Uint32T_ref(p1: in_place_t, __args: TNode_Uint32T) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_UintPtrT_1 {
    #[inline]
    pub unsafe fn new_TNode_UintPtrT_ref(p1: in_place_t, __args: TNode_UintPtrT) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_JSAny_1 {
    #[inline]
    pub unsafe fn new_TNode_JSReceiver_ref(p1: in_place_t, __args: TNode_JSReceiver) -> Self {
        Self { __val_: TNode_JSAny::new_JSReceiver(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_ReadOnly_Undefined_ref(p1: in_place_t, __args: TNode_ReadOnly_Undefined) -> Self {
        Self { __val_: TNode_JSAny::new_ReadOnly_Undefined(__args), __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_JSAny_ref(p1: in_place_t, __args: TNode_JSAny) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_TNode_JSAny(p1: in_place_t, __args: TNode_JSAny) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_CodeStubArguments_1 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_storage_base_isize {
    #[inline]
    pub unsafe fn new_in_place_t_usize_ref(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_destruct_base_isize_1::new_usize(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_CodeStubArguments {
    pub base: __optional_destruct_base_CodeStubArguments_1,
}

impl __optional_storage_base_CodeStubArguments {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_CodeStubArguments_1::new() } }
}

impl __optional_storage_base_MachineType {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_MachineType_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_DescriptorIndexNameValue {
    pub base: __optional_destruct_base_DescriptorIndexNameValue_1,
}

impl __optional_storage_base_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_66d78(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self { base: __optional_destruct_base_DescriptorIndexNameValue_1::new_DescriptorIndexNameValue_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_539f8(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self { base: __optional_destruct_base_DescriptorIndexNameValue_1::new_DescriptorIndexNameValue(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_DescriptorIndexNameValue_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_AllocationSite {
    pub base: __optional_destruct_base_TNode_AllocationSite_1,
}

impl __optional_storage_base_TNode_AllocationSite {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_8db3f(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self { base: __optional_destruct_base_TNode_AllocationSite_1::new_TNode_AllocationSite_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_557b9(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self { base: __optional_destruct_base_TNode_AllocationSite_1::new_TNode_AllocationSite(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_HeapObject_1,
    ) -> Self {
        Self { base: __optional_destruct_base_TNode_AllocationSite_1::new_CheckedNode_HeapObject_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_AllocationSite_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_BoolT {
    pub base: __optional_destruct_base_TNode_BoolT_1,
}

impl __optional_storage_base_TNode_BoolT {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_BoolT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_FixedArray {
    pub base: __optional_destruct_base_TNode_FixedArray_1,
}

impl __optional_storage_base_TNode_FixedArray {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_93ffc(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_destruct_base_TNode_FixedArray_1::new_TNode_FixedArray(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_46a91(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_destruct_base_TNode_FixedArray_1::new_TNode_FixedArray_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_FixedArray_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_Float64T {
    pub base: __optional_destruct_base_TNode_Float64T_1,
}

impl __optional_storage_base_TNode_Float64T {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Float64T) -> Self {
        Self { base: __optional_destruct_base_TNode_Float64T_1::new_TNode_Float64T_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_Float64T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_HeapObject {
    pub base: __optional_destruct_base_TNode_HeapObject_1,
}

impl __optional_storage_base_TNode_HeapObject {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_Union_FeedbackVector_Undefined(
        p1: in_place_t,
        p2: TNode_Union_FeedbackVector_Undefined,
    ) -> Self {
        Self { base: __optional_destruct_base_TNode_HeapObject_1::new_3fc5(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_e9f3e(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self { base: __optional_destruct_base_TNode_HeapObject_1::new_TNode_HeapObject_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_d0397(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self { base: __optional_destruct_base_TNode_HeapObject_1::new_TNode_HeapObject(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FeedbackVector_ref(p1: in_place_t, p2: TNode_FeedbackVector) -> Self {
        Self { base: __optional_destruct_base_TNode_HeapObject_1::new_TNode_FeedbackVector_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FixedArray_ref(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_destruct_base_TNode_HeapObject_1::new_TNode_FixedArray_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_b447_ref(p1: in_place_t, p2: TNode_b447) -> Self {
        Self { base: __optional_destruct_base_TNode_HeapObject_1::new_115c(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_HeapObject_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_Int32T {
    pub base: __optional_destruct_base_TNode_Int32T_1,
}

impl __optional_storage_base_TNode_Int32T {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_1472a(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_destruct_base_TNode_Int32T_1::new_TNode_Int32T_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_f8b74(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_destruct_base_TNode_Int32T_1::new_TNode_Int32T(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_Int32T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_IntPtrT {
    pub base: __optional_destruct_base_TNode_IntPtrT_1,
}

impl __optional_storage_base_TNode_IntPtrT {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_2eeda(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_destruct_base_TNode_IntPtrT_1::__Cr_new_TNode_IntPtrT_ref_in_place_t_TNode_IntPtrT_ref_132_0ec12(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_73ae9(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_destruct_base_TNode_IntPtrT_1::new_TNode_IntPtrT(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_556d2(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_destruct_base_TNode_IntPtrT_1::__Cr_new_TNode_IntPtrT_ref_in_place_t_TNode_IntPtrT_ref_132_befc1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_IntPtrT_1::new() } }
}

impl __optional_storage_base_TNode_JSDispatchHandleT {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_JSDispatchHandleT) -> Self {
        Self { base: __optional_destruct_base_TNode_JSDispatchHandleT_1::new_TNode_JSDispatchHandleT_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_JSDispatchHandleT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_JSReceiver {
    pub base: __optional_destruct_base_TNode_JSReceiver_1,
}

impl __optional_storage_base_TNode_JSReceiver {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_destruct_base_TNode_JSReceiver_1::new_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSObject_ref(p1: in_place_t, p2: TNode_JSObject) -> Self {
        Self { base: __optional_destruct_base_TNode_JSReceiver_1::new_TNode_JSObject_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_JSAnyNotSmi_1,
    ) -> Self {
        Self { base: __optional_destruct_base_TNode_JSReceiver_1::new_CheckedNode_JSAnyNotSmi_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_Object_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_Object_1,
    ) -> Self {
        Self { base: __optional_destruct_base_TNode_JSReceiver_1::new_CheckedNode_Object_1(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_JSReceiver_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_Map {
    pub base: __optional_destruct_base_TNode_Map_1,
}

impl __optional_storage_base_TNode_Map {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_bfc72(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_destruct_base_TNode_Map_1::new_TNode_Map_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_0c010(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_destruct_base_TNode_Map_1::new_TNode_Map(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_Map_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_NativeContext {
    pub base: __optional_destruct_base_TNode_NativeContext_1,
}

impl __optional_storage_base_TNode_NativeContext {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_bd37a(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self { base: __optional_destruct_base_TNode_NativeContext_1::__Cr_new_TNode_NativeContext_ref_in_place_t_TNode_NativeContext_ref_132_dc28f(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_0cebb(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self { base: __optional_destruct_base_TNode_NativeContext_1::__Cr_new_TNode_NativeContext_ref_in_place_t_TNode_NativeContext_ref_132_1e781(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_NativeContext_1::new() } }
}

impl __optional_storage_base_TNode_Object {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_ReadOnly_Undefined(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Name_ref(p1: in_place_t, p2: TNode_Name) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_Name_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_ed755(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_JSAny_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_46494(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_JSAny(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_InternalizedString_ref(p1: in_place_t, p2: TNode_InternalizedString) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_InternalizedString(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_11379(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_String_(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_a31ea(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_String__ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Number_ref(p1: in_place_t, p2: TNode_Number) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_Number(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_c9be5(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_destruct_base_TNode_Object_1::new_TNode_Object(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_0d3a9(p1: in_place_t, p2: TNode_Object) -> Self {
        Self {
            base:
                __optional_destruct_base_TNode_Object_1::__Cr_new_TNode_Object_ref_in_place_t_TNode_Object_ref_132_8d1bb(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_cd0e1(p1: in_place_t, p2: TNode_Object) -> Self {
        Self {
            base:
                __optional_destruct_base_TNode_Object_1::__Cr_new_TNode_Object_ref_in_place_t_TNode_Object_ref_132_03e5d(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_Object_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_Smi {
    pub base: __optional_destruct_base_TNode_Smi_1,
}

impl __optional_storage_base_TNode_Smi {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_61a00(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_destruct_base_TNode_Smi_1::new_TNode_Smi_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_Smi_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_Uint32T {
    pub base: __optional_destruct_base_TNode_Uint32T_1,
}

impl __optional_storage_base_TNode_Uint32T {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Uint32T) -> Self {
        Self { base: __optional_destruct_base_TNode_Uint32T_1::new_TNode_Uint32T_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_Uint32T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_UintPtrT {
    pub base: __optional_destruct_base_TNode_UintPtrT_1,
}

impl __optional_storage_base_TNode_UintPtrT {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_UintPtrT) -> Self {
        Self { base: __optional_destruct_base_TNode_UintPtrT_1::new_TNode_UintPtrT_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_UintPtrT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TNode_JSAny {
    pub base: __optional_destruct_base_TNode_JSAny_1,
}

impl __optional_storage_base_TNode_JSAny {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_destruct_base_TNode_JSAny_1::new_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_destruct_base_TNode_JSAny_1::new_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_21188(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_destruct_base_TNode_JSAny_1::new_TNode_JSAny_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_4d6c8(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_destruct_base_TNode_JSAny_1::new_TNode_JSAny(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TNode_JSAny_1::new() } }
}

impl __optional_storage_base_CodeStubArguments {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_AllocationSite {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_BoolT {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_FixedArray {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_Float64T {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_HeapObject {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_Int32T {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_IntPtrT {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_JSReceiver {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_Map {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_NativeContext {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_Smi {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_Uint32T {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_UintPtrT {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_TNode_JSAny {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_BytecodeHandlerData {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_CodeStubArguments {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut CodeStubArguments { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut PrototypeCheckAssembler_DescriptorIndexNameValue {
        &raw mut (*this).base.__val_
    }
}

impl __optional_storage_base_TNode_AllocationSite {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_AllocationSite { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_BoolT {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_BoolT { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_FixedArray {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_FixedArray { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_Float64T {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_Float64T { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_HeapObject {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_HeapObject { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_Int32T {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_Int32T { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_IntPtrT {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_IntPtrT { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_JSReceiver {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_JSReceiver { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_Map {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_Map { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_NativeContext {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_NativeContext { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_Smi {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_Smi { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_Uint32T {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_Uint32T { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_UintPtrT {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_UintPtrT { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_JSAny {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TNode_JSAny { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_BytecodeHandlerData {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut BytecodeHandlerData { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TNode_IntPtrT {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const TNode_IntPtrT { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_TNode_Map {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const TNode_Map { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_TNode_Object {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const TNode_Object { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_TNode_Smi {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const TNode_Smi { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_TNode_JSAny {
    #[inline]
    pub unsafe fn __get_const(this: *const Self) -> *const TNode_JSAny { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_CodeStubArguments {
    #[inline]
    pub unsafe fn __construct_Function_ptr_ref_4294(
        this: *mut Self,
        __args: *mut Function,
        __args_2: *mut TorqueStructArguments,
    ) {
        __construct_at_8ee1(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TNode_BoolT {
    #[inline]
    pub unsafe fn __construct_TNode_BoolT(this: *mut Self, __args: TNode_BoolT) {
        __construct_at_TNode_BoolT_88d7(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TNode_Float64T {
    #[inline]
    pub unsafe fn __construct_TNode_Float64T(this: *mut Self, __args: TNode_Float64T) {
        __construct_at_TNode_Float64T_fe54(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TNode_IntPtrT {
    #[inline]
    pub unsafe fn __construct_TNode_IntPtrT_ref(this: *mut Self, __args: TNode_IntPtrT) {
        __construct_at_TNode_IntPtrT_6fdd(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_TNode_IntPtrT(this: *mut Self, __args: TNode_IntPtrT) {
        __construct_at_TNode_IntPtrT_0975(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TNode_Object {
    #[inline]
    pub unsafe fn __construct_TNode_String_(this: *mut Self, __args: TNode_String_) {
        __construct_at_TNode_Object_e4d9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TNode_Smi {
    #[inline]
    pub unsafe fn __construct_TNode_Smi_ref(this: *mut Self, __args: TNode_Smi) {
        __construct_at_TNode_Smi_ec2c(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }

    #[inline]
    pub unsafe fn __construct_TNode_Smi(this: *mut Self, __args: TNode_Smi) {
        __construct_at_TNode_Smi_042e(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_copy_base_isize_1 {
    #[inline]
    pub unsafe fn new_in_place_t_usize_ref(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_storage_base_isize::new_in_place_t_usize_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_CodeStubArguments_1 {
    pub base: __optional_storage_base_CodeStubArguments,
}

impl __optional_copy_base_CodeStubArguments_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_CodeStubArguments::new() } }
}

impl __optional_copy_base_MachineType_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_MachineType::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_DescriptorIndexNameValue_1 {
    pub base: __optional_storage_base_DescriptorIndexNameValue,
}

impl __optional_copy_base_DescriptorIndexNameValue_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_DescriptorIndexNameValue::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_0a5ed(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self {
            base:
                __optional_storage_base_DescriptorIndexNameValue::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_66d78(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_73a3f(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self {
            base:
                __optional_storage_base_DescriptorIndexNameValue::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_539f8(
                    p1, p2,
                ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_AllocationSite_1 {
    pub base: __optional_storage_base_TNode_AllocationSite,
}

impl __optional_copy_base_TNode_AllocationSite_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_AllocationSite::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_1564d(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self {
            base: __optional_storage_base_TNode_AllocationSite::__Cr_new_in_place_t_TNode_AllocationSite_ref_557b9(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_d2d6f(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self {
            base: __optional_storage_base_TNode_AllocationSite::__Cr_new_in_place_t_TNode_AllocationSite_ref_8db3f(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_HeapObject_1,
    ) -> Self {
        Self { base: __optional_storage_base_TNode_AllocationSite::new_in_place_t_CheckedNode_HeapObject_1_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_BoolT_1 {
    pub base: __optional_storage_base_TNode_BoolT,
}

impl __optional_copy_base_TNode_BoolT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_BoolT::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_FixedArray_1 {
    pub base: __optional_storage_base_TNode_FixedArray,
}

impl __optional_copy_base_TNode_FixedArray_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_FixedArray::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_068d1(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_storage_base_TNode_FixedArray::__Cr_new_in_place_t_TNode_FixedArray_ref_46a91(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_ca2b8(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_storage_base_TNode_FixedArray::__Cr_new_in_place_t_TNode_FixedArray_ref_93ffc(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_Float64T_1 {
    pub base: __optional_storage_base_TNode_Float64T,
}

impl __optional_copy_base_TNode_Float64T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_Float64T::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Float64T) -> Self {
        Self { base: __optional_storage_base_TNode_Float64T::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_HeapObject_1 {
    pub base: __optional_storage_base_TNode_HeapObject,
}

impl __optional_copy_base_TNode_HeapObject_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_HeapObject::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Union_FeedbackVector_Undefined(
        p1: in_place_t,
        p2: TNode_Union_FeedbackVector_Undefined,
    ) -> Self {
        Self {
            base: __optional_storage_base_TNode_HeapObject::new_in_place_t_TNode_Union_FeedbackVector_Undefined(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_d229d(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self { base: __optional_storage_base_TNode_HeapObject::__Cr_new_in_place_t_TNode_HeapObject_ref_d0397(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_02116(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self { base: __optional_storage_base_TNode_HeapObject::__Cr_new_in_place_t_TNode_HeapObject_ref_e9f3e(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FeedbackVector_ref(p1: in_place_t, p2: TNode_FeedbackVector) -> Self {
        Self { base: __optional_storage_base_TNode_HeapObject::new_in_place_t_TNode_FeedbackVector_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FixedArray_ref(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_storage_base_TNode_HeapObject::new_in_place_t_TNode_FixedArray_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_b447_ref(p1: in_place_t, p2: TNode_b447) -> Self {
        Self { base: __optional_storage_base_TNode_HeapObject::new_in_place_t_TNode_b447_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_Int32T_1 {
    pub base: __optional_storage_base_TNode_Int32T,
}

impl __optional_copy_base_TNode_Int32T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_Int32T::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_22ae3(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_storage_base_TNode_Int32T::__Cr_new_in_place_t_TNode_Int32T_ref_f8b74(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_34b03(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_storage_base_TNode_Int32T::__Cr_new_in_place_t_TNode_Int32T_ref_1472a(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_IntPtrT_1 {
    pub base: __optional_storage_base_TNode_IntPtrT,
}

impl __optional_copy_base_TNode_IntPtrT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_IntPtrT::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_b50fc(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_storage_base_TNode_IntPtrT::__Cr_new_in_place_t_TNode_IntPtrT_ref_556d2(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_46861(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_storage_base_TNode_IntPtrT::__Cr_new_in_place_t_TNode_IntPtrT_ref_73ae9(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_9a8fa(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_storage_base_TNode_IntPtrT::__Cr_new_in_place_t_TNode_IntPtrT_ref_2eeda(p1, p2) }
    }
}

impl __optional_copy_base_TNode_JSDispatchHandleT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_JSDispatchHandleT::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_JSDispatchHandleT) -> Self {
        Self { base: __optional_storage_base_TNode_JSDispatchHandleT::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_JSReceiver_1 {
    pub base: __optional_storage_base_TNode_JSReceiver,
}

impl __optional_copy_base_TNode_JSReceiver_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_JSReceiver::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_storage_base_TNode_JSReceiver::new_in_place_t_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSObject_ref(p1: in_place_t, p2: TNode_JSObject) -> Self {
        Self { base: __optional_storage_base_TNode_JSReceiver::new_in_place_t_TNode_JSObject_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_JSAnyNotSmi_1,
    ) -> Self {
        Self { base: __optional_storage_base_TNode_JSReceiver::new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_Object_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_Object_1,
    ) -> Self {
        Self { base: __optional_storage_base_TNode_JSReceiver::new_in_place_t_CheckedNode_Object_1_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_Map_1 {
    pub base: __optional_storage_base_TNode_Map,
}

impl __optional_copy_base_TNode_Map_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_Map::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_6b413(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_storage_base_TNode_Map::__Cr_new_in_place_t_TNode_Map_ref_0c010(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_974de(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_storage_base_TNode_Map::__Cr_new_in_place_t_TNode_Map_ref_bfc72(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_NativeContext_1 {
    pub base: __optional_storage_base_TNode_NativeContext,
}

impl __optional_copy_base_TNode_NativeContext_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_NativeContext::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_90a92(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self {
            base: __optional_storage_base_TNode_NativeContext::__Cr_new_in_place_t_TNode_NativeContext_ref_bd37a(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_74f52(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self {
            base: __optional_storage_base_TNode_NativeContext::__Cr_new_in_place_t_TNode_NativeContext_ref_0cebb(
                p1, p2,
            ),
        }
    }
}

impl __optional_copy_base_TNode_Object_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_Object::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_storage_base_TNode_Object::new_in_place_t_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Name_ref(p1: in_place_t, p2: TNode_Name) -> Self {
        Self { base: __optional_storage_base_TNode_Object::new_in_place_t_TNode_Name_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_108f7(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_storage_base_TNode_Object::__Cr_new_in_place_t_TNode_JSAny_ref_ed755(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_deb6d(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_storage_base_TNode_Object::__Cr_new_in_place_t_TNode_JSAny_ref_46494(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_InternalizedString_ref(p1: in_place_t, p2: TNode_InternalizedString) -> Self {
        Self { base: __optional_storage_base_TNode_Object::new_in_place_t_TNode_InternalizedString_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_8a31a(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_storage_base_TNode_Object::__Cr_new_in_place_t_TNode_String__ref_a31ea(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_8383b(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_storage_base_TNode_Object::__Cr_new_in_place_t_TNode_String__ref_11379(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Number_ref(p1: in_place_t, p2: TNode_Number) -> Self {
        Self { base: __optional_storage_base_TNode_Object::new_in_place_t_TNode_Number_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_b39fc(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_storage_base_TNode_Object::__Cr_new_in_place_t_TNode_Object_ref_c9be5(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_af21c(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_storage_base_TNode_Object::__Cr_new_in_place_t_TNode_Object_ref_0d3a9(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_a7fdb(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_storage_base_TNode_Object::__Cr_new_in_place_t_TNode_Object_ref_cd0e1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_Smi_1 {
    pub base: __optional_storage_base_TNode_Smi,
}

impl __optional_copy_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_Smi::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_189ae(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_storage_base_TNode_Smi::__Cr_new_in_place_t_TNode_Smi_ref_61a00(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_Uint32T_1 {
    pub base: __optional_storage_base_TNode_Uint32T,
}

impl __optional_copy_base_TNode_Uint32T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_Uint32T::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Uint32T) -> Self {
        Self { base: __optional_storage_base_TNode_Uint32T::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_UintPtrT_1 {
    pub base: __optional_storage_base_TNode_UintPtrT,
}

impl __optional_copy_base_TNode_UintPtrT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_UintPtrT::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_UintPtrT) -> Self {
        Self { base: __optional_storage_base_TNode_UintPtrT::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TNode_JSAny_1 {
    pub base: __optional_storage_base_TNode_JSAny,
}

impl __optional_copy_base_TNode_JSAny_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TNode_JSAny::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_storage_base_TNode_JSAny::new_in_place_t_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_storage_base_TNode_JSAny::new_in_place_t_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_e124a(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_storage_base_TNode_JSAny::__Cr_new_in_place_t_TNode_JSAny_ref_4d6c8(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_98d0a(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_storage_base_TNode_JSAny::__Cr_new_in_place_t_TNode_JSAny_ref_21188(p1, p2) }
    }
}

impl __optional_move_base_isize_1 {
    #[inline]
    pub unsafe fn new_in_place_t_usize_ref(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_base_isize_1::new_in_place_t_usize_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_CodeStubArguments_1 {
    pub base: __optional_copy_base_CodeStubArguments_1,
}

impl __optional_move_base_CodeStubArguments_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_CodeStubArguments_1::new() } }
}

impl __optional_move_base_MachineType_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_MachineType_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_DescriptorIndexNameValue_1 {
    pub base: __optional_copy_base_DescriptorIndexNameValue_1,
}

impl __optional_move_base_DescriptorIndexNameValue_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_8d3d3(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self {
            base:
                __optional_copy_base_DescriptorIndexNameValue_1::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_73a3f(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_e9fd8(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self {
            base:
                __optional_copy_base_DescriptorIndexNameValue_1::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_0a5ed(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_DescriptorIndexNameValue_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_AllocationSite_1 {
    pub base: __optional_copy_base_TNode_AllocationSite_1,
}

impl __optional_move_base_TNode_AllocationSite_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_cbbb0(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self {
            base: __optional_copy_base_TNode_AllocationSite_1::__Cr_new_in_place_t_TNode_AllocationSite_ref_d2d6f(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_ce10f(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self {
            base: __optional_copy_base_TNode_AllocationSite_1::__Cr_new_in_place_t_TNode_AllocationSite_ref_1564d(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_HeapObject_1,
    ) -> Self {
        Self { base: __optional_copy_base_TNode_AllocationSite_1::new_in_place_t_CheckedNode_HeapObject_1_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_AllocationSite_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_BoolT_1 {
    pub base: __optional_copy_base_TNode_BoolT_1,
}

impl __optional_move_base_TNode_BoolT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_BoolT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_FixedArray_1 {
    pub base: __optional_copy_base_TNode_FixedArray_1,
}

impl __optional_move_base_TNode_FixedArray_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_c60b5(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_copy_base_TNode_FixedArray_1::__Cr_new_in_place_t_TNode_FixedArray_ref_068d1(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_b7336(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_copy_base_TNode_FixedArray_1::__Cr_new_in_place_t_TNode_FixedArray_ref_ca2b8(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_FixedArray_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_Float64T_1 {
    pub base: __optional_copy_base_TNode_Float64T_1,
}

impl __optional_move_base_TNode_Float64T_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Float64T) -> Self {
        Self { base: __optional_copy_base_TNode_Float64T_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_Float64T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_HeapObject_1 {
    pub base: __optional_copy_base_TNode_HeapObject_1,
}

impl __optional_move_base_TNode_HeapObject_1 {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_Union_FeedbackVector_Undefined(
        p1: in_place_t,
        p2: TNode_Union_FeedbackVector_Undefined,
    ) -> Self {
        Self {
            base: __optional_copy_base_TNode_HeapObject_1::new_in_place_t_TNode_Union_FeedbackVector_Undefined(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_42741(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self { base: __optional_copy_base_TNode_HeapObject_1::__Cr_new_in_place_t_TNode_HeapObject_ref_02116(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_70cd2(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self { base: __optional_copy_base_TNode_HeapObject_1::__Cr_new_in_place_t_TNode_HeapObject_ref_d229d(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FeedbackVector_ref(p1: in_place_t, p2: TNode_FeedbackVector) -> Self {
        Self { base: __optional_copy_base_TNode_HeapObject_1::new_in_place_t_TNode_FeedbackVector_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FixedArray_ref(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_copy_base_TNode_HeapObject_1::new_in_place_t_TNode_FixedArray_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_b447_ref(p1: in_place_t, p2: TNode_b447) -> Self {
        Self { base: __optional_copy_base_TNode_HeapObject_1::new_in_place_t_TNode_b447_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_HeapObject_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_Int32T_1 {
    pub base: __optional_copy_base_TNode_Int32T_1,
}

impl __optional_move_base_TNode_Int32T_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_58093(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_copy_base_TNode_Int32T_1::__Cr_new_in_place_t_TNode_Int32T_ref_34b03(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_e56ea(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_copy_base_TNode_Int32T_1::__Cr_new_in_place_t_TNode_Int32T_ref_22ae3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_Int32T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_IntPtrT_1 {
    pub base: __optional_copy_base_TNode_IntPtrT_1,
}

impl __optional_move_base_TNode_IntPtrT_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_d2cdc(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_copy_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_9a8fa(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_686e4(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_copy_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_b50fc(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_90290(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_copy_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_46861(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_IntPtrT_1::new() } }
}

impl __optional_move_base_TNode_JSDispatchHandleT_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_JSDispatchHandleT) -> Self {
        Self { base: __optional_copy_base_TNode_JSDispatchHandleT_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_JSDispatchHandleT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_JSReceiver_1 {
    pub base: __optional_copy_base_TNode_JSReceiver_1,
}

impl __optional_move_base_TNode_JSReceiver_1 {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_copy_base_TNode_JSReceiver_1::new_in_place_t_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSObject_ref(p1: in_place_t, p2: TNode_JSObject) -> Self {
        Self { base: __optional_copy_base_TNode_JSReceiver_1::new_in_place_t_TNode_JSObject_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_JSAnyNotSmi_1,
    ) -> Self {
        Self { base: __optional_copy_base_TNode_JSReceiver_1::new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_Object_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_Object_1,
    ) -> Self {
        Self { base: __optional_copy_base_TNode_JSReceiver_1::new_in_place_t_CheckedNode_Object_1_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_JSReceiver_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_Map_1 {
    pub base: __optional_copy_base_TNode_Map_1,
}

impl __optional_move_base_TNode_Map_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_bac6c(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_copy_base_TNode_Map_1::__Cr_new_in_place_t_TNode_Map_ref_6b413(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_7573e(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_copy_base_TNode_Map_1::__Cr_new_in_place_t_TNode_Map_ref_974de(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_Map_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_NativeContext_1 {
    pub base: __optional_copy_base_TNode_NativeContext_1,
}

impl __optional_move_base_TNode_NativeContext_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_88069(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self {
            base: __optional_copy_base_TNode_NativeContext_1::__Cr_new_in_place_t_TNode_NativeContext_ref_74f52(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_232d5(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self {
            base: __optional_copy_base_TNode_NativeContext_1::__Cr_new_in_place_t_TNode_NativeContext_ref_90a92(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_NativeContext_1::new() } }
}

impl __optional_move_base_TNode_Object_1 {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::new_in_place_t_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Name_ref(p1: in_place_t, p2: TNode_Name) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::new_in_place_t_TNode_Name_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_67be3(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::__Cr_new_in_place_t_TNode_JSAny_ref_108f7(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_3299e(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::__Cr_new_in_place_t_TNode_JSAny_ref_deb6d(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_InternalizedString_ref(p1: in_place_t, p2: TNode_InternalizedString) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::new_in_place_t_TNode_InternalizedString_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_bbab0(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::__Cr_new_in_place_t_TNode_String__ref_8383b(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_a88fa(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::__Cr_new_in_place_t_TNode_String__ref_8a31a(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Number_ref(p1: in_place_t, p2: TNode_Number) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::new_in_place_t_TNode_Number_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_41fc7(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_a7fdb(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_00f10(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_b39fc(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_9ded1(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_copy_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_af21c(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_Object_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_Smi_1 {
    pub base: __optional_copy_base_TNode_Smi_1,
}

impl __optional_move_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_b7440(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_copy_base_TNode_Smi_1::__Cr_new_in_place_t_TNode_Smi_ref_189ae(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_Smi_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_Uint32T_1 {
    pub base: __optional_copy_base_TNode_Uint32T_1,
}

impl __optional_move_base_TNode_Uint32T_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Uint32T) -> Self {
        Self { base: __optional_copy_base_TNode_Uint32T_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_Uint32T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_UintPtrT_1 {
    pub base: __optional_copy_base_TNode_UintPtrT_1,
}

impl __optional_move_base_TNode_UintPtrT_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_UintPtrT) -> Self {
        Self { base: __optional_copy_base_TNode_UintPtrT_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_UintPtrT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TNode_JSAny_1 {
    pub base: __optional_copy_base_TNode_JSAny_1,
}

impl __optional_move_base_TNode_JSAny_1 {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_copy_base_TNode_JSAny_1::new_in_place_t_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_copy_base_TNode_JSAny_1::new_in_place_t_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_5c40a(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_copy_base_TNode_JSAny_1::__Cr_new_in_place_t_TNode_JSAny_ref_98d0a(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_61a30(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_copy_base_TNode_JSAny_1::__Cr_new_in_place_t_TNode_JSAny_ref_e124a(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TNode_JSAny_1::new() } }
}

impl __optional_copy_assign_base_isize_1 {
    #[inline]
    pub unsafe fn new_in_place_t_usize_ref(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_move_base_isize_1::new_in_place_t_usize_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_CodeStubArguments_1 {
    pub base: __optional_move_base_CodeStubArguments_1,
}

impl __optional_copy_assign_base_CodeStubArguments_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_CodeStubArguments_1::new() } }
}

impl __optional_copy_assign_base_MachineType_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_MachineType_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_DescriptorIndexNameValue_1 {
    pub base: __optional_move_base_DescriptorIndexNameValue_1,
}

impl __optional_copy_assign_base_DescriptorIndexNameValue_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_DescriptorIndexNameValue_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_8dba0(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self {
            base:
                __optional_move_base_DescriptorIndexNameValue_1::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_e9fd8(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_e07b4(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self {
            base:
                __optional_move_base_DescriptorIndexNameValue_1::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_8d3d3(
                    p1, p2,
                ),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_AllocationSite_1 {
    pub base: __optional_move_base_TNode_AllocationSite_1,
}

impl __optional_copy_assign_base_TNode_AllocationSite_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_AllocationSite_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_75e54(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self {
            base: __optional_move_base_TNode_AllocationSite_1::__Cr_new_in_place_t_TNode_AllocationSite_ref_ce10f(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_2c800(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self {
            base: __optional_move_base_TNode_AllocationSite_1::__Cr_new_in_place_t_TNode_AllocationSite_ref_cbbb0(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_HeapObject_1,
    ) -> Self {
        Self { base: __optional_move_base_TNode_AllocationSite_1::new_in_place_t_CheckedNode_HeapObject_1_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_BoolT_1 {
    pub base: __optional_move_base_TNode_BoolT_1,
}

impl __optional_copy_assign_base_TNode_BoolT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_BoolT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_FixedArray_1 {
    pub base: __optional_move_base_TNode_FixedArray_1,
}

impl __optional_copy_assign_base_TNode_FixedArray_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_FixedArray_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_e5818(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_move_base_TNode_FixedArray_1::__Cr_new_in_place_t_TNode_FixedArray_ref_b7336(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_1c752(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_move_base_TNode_FixedArray_1::__Cr_new_in_place_t_TNode_FixedArray_ref_c60b5(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_Float64T_1 {
    pub base: __optional_move_base_TNode_Float64T_1,
}

impl __optional_copy_assign_base_TNode_Float64T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_Float64T_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Float64T) -> Self {
        Self { base: __optional_move_base_TNode_Float64T_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_HeapObject_1 {
    pub base: __optional_move_base_TNode_HeapObject_1,
}

impl __optional_copy_assign_base_TNode_HeapObject_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_HeapObject_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Union_FeedbackVector_Undefined(
        p1: in_place_t,
        p2: TNode_Union_FeedbackVector_Undefined,
    ) -> Self {
        Self {
            base: __optional_move_base_TNode_HeapObject_1::new_in_place_t_TNode_Union_FeedbackVector_Undefined(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_0d456(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self { base: __optional_move_base_TNode_HeapObject_1::__Cr_new_in_place_t_TNode_HeapObject_ref_42741(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_5e52f(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self { base: __optional_move_base_TNode_HeapObject_1::__Cr_new_in_place_t_TNode_HeapObject_ref_70cd2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FeedbackVector_ref(p1: in_place_t, p2: TNode_FeedbackVector) -> Self {
        Self { base: __optional_move_base_TNode_HeapObject_1::new_in_place_t_TNode_FeedbackVector_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FixedArray_ref(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_move_base_TNode_HeapObject_1::new_in_place_t_TNode_FixedArray_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_b447_ref(p1: in_place_t, p2: TNode_b447) -> Self {
        Self { base: __optional_move_base_TNode_HeapObject_1::new_in_place_t_TNode_b447_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_Int32T_1 {
    pub base: __optional_move_base_TNode_Int32T_1,
}

impl __optional_copy_assign_base_TNode_Int32T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_Int32T_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_bf63f(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_move_base_TNode_Int32T_1::__Cr_new_in_place_t_TNode_Int32T_ref_58093(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_15058(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_move_base_TNode_Int32T_1::__Cr_new_in_place_t_TNode_Int32T_ref_e56ea(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_IntPtrT_1 {
    pub base: __optional_move_base_TNode_IntPtrT_1,
}

impl __optional_copy_assign_base_TNode_IntPtrT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_IntPtrT_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_b0401(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_move_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_d2cdc(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_4bf31(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_move_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_90290(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_f2eb1(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_move_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_686e4(p1, p2) }
    }
}

impl __optional_copy_assign_base_TNode_JSDispatchHandleT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_JSDispatchHandleT_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_JSDispatchHandleT) -> Self {
        Self { base: __optional_move_base_TNode_JSDispatchHandleT_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_JSReceiver_1 {
    pub base: __optional_move_base_TNode_JSReceiver_1,
}

impl __optional_copy_assign_base_TNode_JSReceiver_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_JSReceiver_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_move_base_TNode_JSReceiver_1::new_in_place_t_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSObject_ref(p1: in_place_t, p2: TNode_JSObject) -> Self {
        Self { base: __optional_move_base_TNode_JSReceiver_1::new_in_place_t_TNode_JSObject_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_JSAnyNotSmi_1,
    ) -> Self {
        Self { base: __optional_move_base_TNode_JSReceiver_1::new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_Object_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_Object_1,
    ) -> Self {
        Self { base: __optional_move_base_TNode_JSReceiver_1::new_in_place_t_CheckedNode_Object_1_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_Map_1 {
    pub base: __optional_move_base_TNode_Map_1,
}

impl __optional_copy_assign_base_TNode_Map_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_Map_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_38205(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_move_base_TNode_Map_1::__Cr_new_in_place_t_TNode_Map_ref_7573e(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_4974a(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_move_base_TNode_Map_1::__Cr_new_in_place_t_TNode_Map_ref_bac6c(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_NativeContext_1 {
    pub base: __optional_move_base_TNode_NativeContext_1,
}

impl __optional_copy_assign_base_TNode_NativeContext_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_NativeContext_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_73291(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self {
            base: __optional_move_base_TNode_NativeContext_1::__Cr_new_in_place_t_TNode_NativeContext_ref_232d5(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_b33d0(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self {
            base: __optional_move_base_TNode_NativeContext_1::__Cr_new_in_place_t_TNode_NativeContext_ref_88069(p1, p2),
        }
    }
}

impl __optional_copy_assign_base_TNode_Object_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_Object_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::new_in_place_t_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Name_ref(p1: in_place_t, p2: TNode_Name) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::new_in_place_t_TNode_Name_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_6df12(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::__Cr_new_in_place_t_TNode_JSAny_ref_3299e(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_0ed27(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::__Cr_new_in_place_t_TNode_JSAny_ref_67be3(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_InternalizedString_ref(p1: in_place_t, p2: TNode_InternalizedString) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::new_in_place_t_TNode_InternalizedString_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_0061c(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::__Cr_new_in_place_t_TNode_String__ref_bbab0(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_4f41f(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::__Cr_new_in_place_t_TNode_String__ref_a88fa(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Number_ref(p1: in_place_t, p2: TNode_Number) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::new_in_place_t_TNode_Number_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_4a31a(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_41fc7(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_af0e3(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_00f10(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_da413(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_move_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_9ded1(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_Smi_1 {
    pub base: __optional_move_base_TNode_Smi_1,
}

impl __optional_copy_assign_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_Smi_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_49719(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_move_base_TNode_Smi_1::__Cr_new_in_place_t_TNode_Smi_ref_b7440(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_Uint32T_1 {
    pub base: __optional_move_base_TNode_Uint32T_1,
}

impl __optional_copy_assign_base_TNode_Uint32T_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_Uint32T_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Uint32T) -> Self {
        Self { base: __optional_move_base_TNode_Uint32T_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_UintPtrT_1 {
    pub base: __optional_move_base_TNode_UintPtrT_1,
}

impl __optional_copy_assign_base_TNode_UintPtrT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_UintPtrT_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_UintPtrT) -> Self {
        Self { base: __optional_move_base_TNode_UintPtrT_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TNode_JSAny_1 {
    pub base: __optional_move_base_TNode_JSAny_1,
}

impl __optional_copy_assign_base_TNode_JSAny_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TNode_JSAny_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_move_base_TNode_JSAny_1::new_in_place_t_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_move_base_TNode_JSAny_1::new_in_place_t_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_de3ea(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_move_base_TNode_JSAny_1::__Cr_new_in_place_t_TNode_JSAny_ref_61a30(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_d8fd9(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_move_base_TNode_JSAny_1::__Cr_new_in_place_t_TNode_JSAny_ref_5c40a(p1, p2) }
    }
}

impl __optional_move_assign_base_isize_1 {
    #[inline]
    pub unsafe fn new_in_place_t_usize_ref(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_assign_base_isize_1::new_in_place_t_usize_ref(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_CodeStubArguments_1 {
    pub base: __optional_copy_assign_base_CodeStubArguments_1,
}

impl __optional_move_assign_base_CodeStubArguments_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_CodeStubArguments_1::new() } }
}

impl __optional_move_assign_base_MachineType_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_MachineType_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_DescriptorIndexNameValue_1 {
    pub base: __optional_copy_assign_base_DescriptorIndexNameValue_1,
}

impl __optional_move_assign_base_DescriptorIndexNameValue_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_a0e05(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self { base: __optional_copy_assign_base_DescriptorIndexNameValue_1::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_e07b4(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_DescriptorIndexNameValue_ref_9afb8(
        p1: in_place_t,
        p2: PrototypeCheckAssembler_DescriptorIndexNameValue,
    ) -> Self {
        Self { base: __optional_copy_assign_base_DescriptorIndexNameValue_1::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_8dba0(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_DescriptorIndexNameValue_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_AllocationSite_1 {
    pub base: __optional_copy_assign_base_TNode_AllocationSite_1,
}

impl __optional_move_assign_base_TNode_AllocationSite_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_f7db2(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self {
            base:
                __optional_copy_assign_base_TNode_AllocationSite_1::__Cr_new_in_place_t_TNode_AllocationSite_ref_75e54(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_AllocationSite_ref_71913(p1: in_place_t, p2: TNode_AllocationSite) -> Self {
        Self {
            base:
                __optional_copy_assign_base_TNode_AllocationSite_1::__Cr_new_in_place_t_TNode_AllocationSite_ref_2c800(
                    p1, p2,
                ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_HeapObject_1,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_AllocationSite_1::new_in_place_t_CheckedNode_HeapObject_1_ref(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_AllocationSite_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_BoolT_1 {
    pub base: __optional_copy_assign_base_TNode_BoolT_1,
}

impl __optional_move_assign_base_TNode_BoolT_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_BoolT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_FixedArray_1 {
    pub base: __optional_copy_assign_base_TNode_FixedArray_1,
}

impl __optional_move_assign_base_TNode_FixedArray_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_c4ab7(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_FixedArray_1::__Cr_new_in_place_t_TNode_FixedArray_ref_1c752(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_FixedArray_ref_dd4c4(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_FixedArray_1::__Cr_new_in_place_t_TNode_FixedArray_ref_e5818(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_FixedArray_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_Float64T_1 {
    pub base: __optional_copy_assign_base_TNode_Float64T_1,
}

impl __optional_move_assign_base_TNode_Float64T_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Float64T) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Float64T_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_Float64T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_HeapObject_1 {
    pub base: __optional_copy_assign_base_TNode_HeapObject_1,
}

impl __optional_move_assign_base_TNode_HeapObject_1 {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_Union_FeedbackVector_Undefined(
        p1: in_place_t,
        p2: TNode_Union_FeedbackVector_Undefined,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_HeapObject_1::new_in_place_t_TNode_Union_FeedbackVector_Undefined(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_bb505(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_HeapObject_1::__Cr_new_in_place_t_TNode_HeapObject_ref_5e52f(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_HeapObject_ref_a9605(p1: in_place_t, p2: TNode_HeapObject) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_HeapObject_1::__Cr_new_in_place_t_TNode_HeapObject_ref_0d456(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FeedbackVector_ref(p1: in_place_t, p2: TNode_FeedbackVector) -> Self {
        Self { base: __optional_copy_assign_base_TNode_HeapObject_1::new_in_place_t_TNode_FeedbackVector_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_FixedArray_ref(p1: in_place_t, p2: TNode_FixedArray) -> Self {
        Self { base: __optional_copy_assign_base_TNode_HeapObject_1::new_in_place_t_TNode_FixedArray_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_b447_ref(p1: in_place_t, p2: TNode_b447) -> Self {
        Self { base: __optional_copy_assign_base_TNode_HeapObject_1::new_in_place_t_TNode_b447_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_HeapObject_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_Int32T_1 {
    pub base: __optional_copy_assign_base_TNode_Int32T_1,
}

impl __optional_move_assign_base_TNode_Int32T_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_6f1bf(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Int32T_1::__Cr_new_in_place_t_TNode_Int32T_ref_15058(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Int32T_ref_35553(p1: in_place_t, p2: TNode_Int32T) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Int32T_1::__Cr_new_in_place_t_TNode_Int32T_ref_bf63f(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_Int32T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_IntPtrT_1 {
    pub base: __optional_copy_assign_base_TNode_IntPtrT_1,
}

impl __optional_move_assign_base_TNode_IntPtrT_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_f1a8b(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_copy_assign_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_f2eb1(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_b468b(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_copy_assign_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_b0401(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_IntPtrT_ref_4d097(p1: in_place_t, p2: TNode_IntPtrT) -> Self {
        Self { base: __optional_copy_assign_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_4bf31(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_IntPtrT_1::new() } }
}

impl __optional_move_assign_base_TNode_JSDispatchHandleT_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_JSDispatchHandleT) -> Self {
        Self { base: __optional_copy_assign_base_TNode_JSDispatchHandleT_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_JSDispatchHandleT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_JSReceiver_1 {
    pub base: __optional_copy_assign_base_TNode_JSReceiver_1,
}

impl __optional_move_assign_base_TNode_JSReceiver_1 {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_copy_assign_base_TNode_JSReceiver_1::new_in_place_t_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSObject_ref(p1: in_place_t, p2: TNode_JSObject) -> Self {
        Self { base: __optional_copy_assign_base_TNode_JSReceiver_1::new_in_place_t_TNode_JSObject_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_JSAnyNotSmi_1,
    ) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_JSReceiver_1::new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(p1, p2),
        }
    }

    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_Object_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode_Object_1,
    ) -> Self {
        Self { base: __optional_copy_assign_base_TNode_JSReceiver_1::new_in_place_t_CheckedNode_Object_1_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_JSReceiver_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_Map_1 {
    pub base: __optional_copy_assign_base_TNode_Map_1,
}

impl __optional_move_assign_base_TNode_Map_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_123fc(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Map_1::__Cr_new_in_place_t_TNode_Map_ref_4974a(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Map_ref_d147e(p1: in_place_t, p2: TNode_Map) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Map_1::__Cr_new_in_place_t_TNode_Map_ref_38205(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_Map_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_NativeContext_1 {
    pub base: __optional_copy_assign_base_TNode_NativeContext_1,
}

impl __optional_move_assign_base_TNode_NativeContext_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_20331(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_NativeContext_1::__Cr_new_in_place_t_TNode_NativeContext_ref_73291(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_NativeContext_ref_7e31d(p1: in_place_t, p2: TNode_NativeContext) -> Self {
        Self {
            base: __optional_copy_assign_base_TNode_NativeContext_1::__Cr_new_in_place_t_TNode_NativeContext_ref_b33d0(
                p1, p2,
            ),
        }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_NativeContext_1::new() } }
}

impl __optional_move_assign_base_TNode_Object_1 {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::new_in_place_t_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Name_ref(p1: in_place_t, p2: TNode_Name) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::new_in_place_t_TNode_Name_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_90d90(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_JSAny_ref_0ed27(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_71e22(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_JSAny_ref_6df12(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_InternalizedString_ref(p1: in_place_t, p2: TNode_InternalizedString) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::new_in_place_t_TNode_InternalizedString_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_5234c(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_String__ref_0061c(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_String__ref_b2203(p1: in_place_t, p2: TNode_String_) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_String__ref_4f41f(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_Number_ref(p1: in_place_t, p2: TNode_Number) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::new_in_place_t_TNode_Number_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_eea18(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_4a31a(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_c62e0(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_af0e3(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Object_ref_d4697(p1: in_place_t, p2: TNode_Object) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_da413(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_Object_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_Smi_1 {
    pub base: __optional_copy_assign_base_TNode_Smi_1,
}

impl __optional_move_assign_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_eddd6(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Smi_1::__Cr_new_in_place_t_TNode_Smi_ref_49719(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_Smi_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_Uint32T_1 {
    pub base: __optional_copy_assign_base_TNode_Uint32T_1,
}

impl __optional_move_assign_base_TNode_Uint32T_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_Uint32T) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Uint32T_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_Uint32T_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_UintPtrT_1 {
    pub base: __optional_copy_assign_base_TNode_UintPtrT_1,
}

impl __optional_move_assign_base_TNode_UintPtrT_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: TNode_UintPtrT) -> Self {
        Self { base: __optional_copy_assign_base_TNode_UintPtrT_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_UintPtrT_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TNode_JSAny_1 {
    pub base: __optional_copy_assign_base_TNode_JSAny_1,
}

impl __optional_move_assign_base_TNode_JSAny_1 {
    #[inline]
    pub unsafe fn new_in_place_t_TNode_JSReceiver_ref(p1: in_place_t, p2: TNode_JSReceiver) -> Self {
        Self { base: __optional_copy_assign_base_TNode_JSAny_1::new_in_place_t_TNode_JSReceiver_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new_in_place_t_TNode_ReadOnly_Undefined_ref(p1: in_place_t, p2: TNode_ReadOnly_Undefined) -> Self {
        Self { base: __optional_copy_assign_base_TNode_JSAny_1::new_in_place_t_TNode_ReadOnly_Undefined_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_e8cbd(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_copy_assign_base_TNode_JSAny_1::__Cr_new_in_place_t_TNode_JSAny_ref_de3ea(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_JSAny_ref_2e5f0(p1: in_place_t, p2: TNode_JSAny) -> Self {
        Self { base: __optional_copy_assign_base_TNode_JSAny_1::__Cr_new_in_place_t_TNode_JSAny_ref_d8fd9(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TNode_JSAny_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_CodeStubArguments {
    pub base: __optional_move_assign_base_CodeStubArguments_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_DescriptorIndexNameValue {
    pub base: __optional_move_assign_base_DescriptorIndexNameValue_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_AllocationSite {
    pub base: __optional_move_assign_base_TNode_AllocationSite_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_BoolT {
    pub base: __optional_move_assign_base_TNode_BoolT_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_FixedArray {
    pub base: __optional_move_assign_base_TNode_FixedArray_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_Float64T {
    pub base: __optional_move_assign_base_TNode_Float64T_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_HeapObject {
    pub base: __optional_move_assign_base_TNode_HeapObject_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_Int32T {
    pub base: __optional_move_assign_base_TNode_Int32T_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_IntPtrT {
    pub base: __optional_move_assign_base_TNode_IntPtrT_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_JSReceiver {
    pub base: __optional_move_assign_base_TNode_JSReceiver_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_Map {
    pub base: __optional_move_assign_base_TNode_Map_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_NativeContext {
    pub base: __optional_move_assign_base_TNode_NativeContext_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_Smi {
    pub base: __optional_move_assign_base_TNode_Smi_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_Uint32T {
    pub base: __optional_move_assign_base_TNode_Uint32T_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_UintPtrT {
    pub base: __optional_move_assign_base_TNode_UintPtrT_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TNode_JSAny {
    pub base: __optional_move_assign_base_TNode_JSAny_1,
}

impl optional_CodeStubArguments {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_CodeStubArguments_1::new() } }
}

impl optional_TNode_BoolT {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TNode_BoolT_1::new() } }
}

impl optional_TNode_FixedArray {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TNode_FixedArray_1::new() } }
}

impl optional_TNode_Float64T {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TNode_Float64T_1::new() } }
}

impl optional_TNode_HeapObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TNode_HeapObject_1::new() } }
}

impl optional_TNode_NativeContext {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TNode_NativeContext_1::new() } }
}

impl optional_TNode_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TNode_Object_1::new() } }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TNode_Smi_1::new() } }
}

impl optional_TNode_UintPtrT {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TNode_UintPtrT_1::new() } }
}

impl optional_MachineType {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_MachineType_1::new() } }
}

impl optional_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_DescriptorIndexNameValue_1::new() }
    }
}

impl optional_RootIndex {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_RootIndex_1::new() } }
}

impl optional_TNode_AllocationSite {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_TNode_AllocationSite_1::new() }
    }
}

impl optional_TNode_FixedArray {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_TNode_FixedArray_1::new() }
    }
}

impl optional_TNode_Float64T {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_TNode_Float64T_1::new() }
    }
}

impl optional_TNode_HeapObject {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_TNode_HeapObject_1::new() }
    }
}

impl optional_TNode_Int32T {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_TNode_Int32T_1::new() } }
}

impl optional_TNode_IntPtrT {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_TNode_IntPtrT_1::new() } }
}

impl optional_TNode_JSDispatchHandleT {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_TNode_JSDispatchHandleT_1::new() }
    }
}

impl optional_TNode_JSReceiver {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_TNode_JSReceiver_1::new() } }
}

impl optional_TNode_Map {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_TNode_Map_1::new() } }
}

impl optional_TNode_Object {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_TNode_Object_1::new() }
    }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn new_nullopt_t(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_TNode_Smi_1::new() } }
}

impl optional_TNode_Uint32T {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_TNode_Uint32T_1::new() } }
}

impl optional_TNode_JSAny {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_TNode_JSAny_1::new() } }
}

impl optional_isize {
    #[inline]
    pub unsafe fn new_usize_0(__v: usize) -> Self {
        Self { base: __optional_move_assign_base_isize_1::new_in_place_t_usize_ref(in_place, __v) }
    }
}

impl optional_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn new_DescriptorIndexNameValue_ref_0(__v: PrototypeCheckAssembler_DescriptorIndexNameValue) -> Self {
        Self { base: __optional_move_assign_base_DescriptorIndexNameValue_1::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_9afb8(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_DescriptorIndexNameValue_0(__v: PrototypeCheckAssembler_DescriptorIndexNameValue) -> Self {
        Self { base: __optional_move_assign_base_DescriptorIndexNameValue_1::__Cr_new_in_place_t_DescriptorIndexNameValue_ref_a0e05(in_place, __v) }
    }
}

impl optional_TNode_AllocationSite {
    #[inline]
    pub unsafe fn new_TNode_AllocationSite_ref_0(__v: TNode_AllocationSite) -> Self {
        Self {
            base:
                __optional_move_assign_base_TNode_AllocationSite_1::__Cr_new_in_place_t_TNode_AllocationSite_ref_71913(
                    in_place, __v,
                ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_AllocationSite_0(__v: TNode_AllocationSite) -> Self {
        Self {
            base:
                __optional_move_assign_base_TNode_AllocationSite_1::__Cr_new_in_place_t_TNode_AllocationSite_ref_f7db2(
                    in_place, __v,
                ),
        }
    }

    #[inline]
    pub unsafe fn new_CheckedNode_HeapObject_1_0(__v: *mut CodeAssembler_CheckedNode_HeapObject_1) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_AllocationSite_1::new_in_place_t_CheckedNode_HeapObject_1_ref(
                in_place, __v,
            ),
        }
    }
}

impl optional_TNode_FixedArray {
    #[inline]
    pub unsafe fn new_TNode_FixedArray_ref_0(__v: TNode_FixedArray) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_FixedArray_1::__Cr_new_in_place_t_TNode_FixedArray_ref_c4ab7(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_FixedArray_0(__v: TNode_FixedArray) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_FixedArray_1::__Cr_new_in_place_t_TNode_FixedArray_ref_dd4c4(
                in_place, __v,
            ),
        }
    }
}

impl optional_TNode_Float64T {
    #[inline]
    pub unsafe fn new_TNode_Float64T_ref_0(__v: TNode_Float64T) -> Self {
        Self { base: __optional_move_assign_base_TNode_Float64T_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_TNode_HeapObject {
    #[inline]
    pub unsafe fn new_TNode_FeedbackVector_ref_0(__v: TNode_FeedbackVector) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_HeapObject_1::new_in_place_t_TNode_FeedbackVector_ref(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_FixedArray_ref_0(__v: TNode_FixedArray) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_HeapObject_1::new_in_place_t_TNode_FixedArray_ref(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_HeapObject_ref_0(__v: TNode_HeapObject) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_HeapObject_1::__Cr_new_in_place_t_TNode_HeapObject_ref_a9605(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_HeapObject_0(__v: TNode_HeapObject) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_HeapObject_1::__Cr_new_in_place_t_TNode_HeapObject_ref_bb505(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_b765(__v: TNode_Union_FeedbackVector_Undefined) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_HeapObject_1::new_in_place_t_TNode_Union_FeedbackVector_Undefined(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_5293(__v: TNode_b447) -> Self {
        Self { base: __optional_move_assign_base_TNode_HeapObject_1::new_in_place_t_TNode_b447_ref(in_place, __v) }
    }
}

impl optional_TNode_Int32T {
    #[inline]
    pub unsafe fn new_TNode_Int32T_ref_0(__v: TNode_Int32T) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Int32T_1::__Cr_new_in_place_t_TNode_Int32T_ref_35553(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_Int32T_0(__v: TNode_Int32T) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Int32T_1::__Cr_new_in_place_t_TNode_Int32T_ref_6f1bf(in_place, __v),
        }
    }
}

impl optional_TNode_IntPtrT {
    #[inline]
    pub unsafe fn __Cr_new_TNode_IntPtrT_ref_0_TNode_IntPtrT_ref_389_2c431(__v: TNode_IntPtrT) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_b468b(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_TNode_IntPtrT_ref_0_TNode_IntPtrT_ref_389_43af5(__v: TNode_IntPtrT) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_f1a8b(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_IntPtrT_0(__v: TNode_IntPtrT) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_IntPtrT_1::__Cr_new_in_place_t_TNode_IntPtrT_ref_4d097(
                in_place, __v,
            ),
        }
    }
}

impl optional_TNode_JSDispatchHandleT {
    #[inline]
    pub unsafe fn new_TNode_JSDispatchHandleT_ref_0(__v: TNode_JSDispatchHandleT) -> Self {
        Self { base: __optional_move_assign_base_TNode_JSDispatchHandleT_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_TNode_JSReceiver {
    #[inline]
    pub unsafe fn new_TNode_JSObject_ref_0(__v: TNode_JSObject) -> Self {
        Self { base: __optional_move_assign_base_TNode_JSReceiver_1::new_in_place_t_TNode_JSObject_ref(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_TNode_JSReceiver_ref_0(__v: TNode_JSReceiver) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_JSReceiver_1::new_in_place_t_TNode_JSReceiver_ref(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_CheckedNode_Object_1_0(__v: *mut CodeAssembler_CheckedNode_Object_1) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_JSReceiver_1::new_in_place_t_CheckedNode_Object_1_ref(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_CheckedNode_JSAnyNotSmi_1_0(__v: *mut CodeAssembler_CheckedNode_JSAnyNotSmi_1) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_JSReceiver_1::new_in_place_t_CheckedNode_JSAnyNotSmi_1_ref(
                in_place, __v,
            ),
        }
    }
}

impl optional_TNode_Map {
    #[inline]
    pub unsafe fn new_TNode_Map_ref_0(__v: TNode_Map) -> Self {
        Self { base: __optional_move_assign_base_TNode_Map_1::__Cr_new_in_place_t_TNode_Map_ref_d147e(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_TNode_Map_0(__v: TNode_Map) -> Self {
        Self { base: __optional_move_assign_base_TNode_Map_1::__Cr_new_in_place_t_TNode_Map_ref_123fc(in_place, __v) }
    }
}

impl optional_TNode_NativeContext {
    #[inline]
    pub unsafe fn __Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b4276(
        __v: TNode_NativeContext,
    ) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_NativeContext_1::__Cr_new_in_place_t_TNode_NativeContext_ref_7e31d(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_TNode_NativeContext_ref_0_TNode_NativeContext_ref_389_b38df(
        __v: TNode_NativeContext,
    ) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_NativeContext_1::__Cr_new_in_place_t_TNode_NativeContext_ref_20331(
                in_place, __v,
            ),
        }
    }
}

impl optional_TNode_Object {
    #[inline]
    pub unsafe fn __Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_3c7eb(__v: TNode_Object) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_d4697(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_InternalizedString_0(__v: TNode_InternalizedString) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::new_in_place_t_TNode_InternalizedString_ref(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_Name_ref_0(__v: TNode_Name) -> Self {
        Self { base: __optional_move_assign_base_TNode_Object_1::new_in_place_t_TNode_Name_ref(in_place, __v) }
    }

    #[inline]
    pub unsafe fn __Cr_new_TNode_Object_ref_0_TNode_Object_ref_389_12cda(__v: TNode_Object) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_eea18(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_Object_0(__v: TNode_Object) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_Object_ref_c62e0(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_ReadOnly_Undefined_0(__v: TNode_ReadOnly_Undefined) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::new_in_place_t_TNode_ReadOnly_Undefined_ref(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_String__ref_0(__v: TNode_String_) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_String__ref_b2203(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_String__0(__v: TNode_String_) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_String__ref_5234c(
                in_place, __v,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_0(__v: TNode_JSAny) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_JSAny_ref_90d90(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_JSAny_0(__v: TNode_JSAny) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_Object_1::__Cr_new_in_place_t_TNode_JSAny_ref_71e22(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_Number_0(__v: TNode_Number) -> Self {
        Self { base: __optional_move_assign_base_TNode_Object_1::new_in_place_t_TNode_Number_ref(in_place, __v) }
    }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn new_TNode_Smi_ref_0(__v: TNode_Smi) -> Self {
        Self { base: __optional_move_assign_base_TNode_Smi_1::__Cr_new_in_place_t_TNode_Smi_ref_eddd6(in_place, __v) }
    }
}

impl optional_TNode_Uint32T {
    #[inline]
    pub unsafe fn new_TNode_Uint32T_ref_0(__v: TNode_Uint32T) -> Self {
        Self { base: __optional_move_assign_base_TNode_Uint32T_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_TNode_UintPtrT {
    #[inline]
    pub unsafe fn new_TNode_UintPtrT_ref_0(__v: TNode_UintPtrT) -> Self {
        Self { base: __optional_move_assign_base_TNode_UintPtrT_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_TNode_JSAny {
    #[inline]
    pub unsafe fn new_TNode_JSReceiver_ref_0(__v: TNode_JSReceiver) -> Self {
        Self { base: __optional_move_assign_base_TNode_JSAny_1::new_in_place_t_TNode_JSReceiver_ref(in_place, __v) }
    }

    #[inline]
    pub unsafe fn new_TNode_ReadOnly_Undefined_ref_0(__v: TNode_ReadOnly_Undefined) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_JSAny_1::new_in_place_t_TNode_ReadOnly_Undefined_ref(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_0(__v: TNode_JSAny) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_JSAny_1::__Cr_new_in_place_t_TNode_JSAny_ref_2e5f0(in_place, __v),
        }
    }

    #[inline]
    pub unsafe fn new_TNode_JSAny_0(__v: TNode_JSAny) -> Self {
        Self {
            base: __optional_move_assign_base_TNode_JSAny_1::__Cr_new_in_place_t_TNode_JSAny_ref_e8cbd(in_place, __v),
        }
    }
}

impl optional_TNode_BoolT {
    // LWG2756
    #[inline]
    pub unsafe fn op_assign_TNode_BoolT_0(this: *mut Self, __v: TNode_BoolT) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_TNode_BoolT::__get(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            __optional_storage_base_TNode_BoolT::__construct_TNode_BoolT(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_TNode_Float64T {
    #[inline]
    pub unsafe fn op_assign_TNode_Float64T_0(this: *mut Self, __v: TNode_Float64T) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_TNode_Float64T::__get(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            __optional_storage_base_TNode_Float64T::__construct_TNode_Float64T(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_TNode_IntPtrT {
    #[inline]
    pub unsafe fn op_assign_TNode_IntPtrT_ref_0(this: *mut Self, __v: TNode_IntPtrT) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_TNode_IntPtrT::__get(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            __optional_storage_base_TNode_IntPtrT::__construct_TNode_IntPtrT_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_TNode_IntPtrT_0(this: *mut Self, __v: TNode_IntPtrT) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_TNode_IntPtrT::__get(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            __optional_storage_base_TNode_IntPtrT::__construct_TNode_IntPtrT(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_TNode_Object {
    #[inline]
    pub unsafe fn op_assign_TNode_String__0(this: *mut Self, __v: TNode_String_) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_TNode_Object::__get(&raw mut (*this).base.base.base.base.base) =
                TNode_Object::new_String_(__v);
        } else {
            __optional_storage_base_TNode_Object::__construct_TNode_String_(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn op_assign_TNode_Smi_ref_0(this: *mut Self, __v: TNode_Smi) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_TNode_Smi::__get(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            __optional_storage_base_TNode_Smi::__construct_TNode_Smi_ref(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }

    #[inline]
    pub unsafe fn op_assign_TNode_Smi_0(this: *mut Self, __v: TNode_Smi) -> *mut Self {
        if (*this).base.base.base.base.base.has_value() {
            *__optional_storage_base_TNode_Smi::__get(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            __optional_storage_base_TNode_Smi::__construct_TNode_Smi(&raw mut (*this).base.base.base.base.base, __v);
        }
        this
    }
}

impl optional_CodeStubArguments {
    #[inline]
    pub unsafe fn emplace_Function_ptr_ref_20a9(
        this: *mut Self,
        __args: *mut *mut Function,
        __args_2: *mut TorqueStructArguments,
    ) -> *mut CodeStubArguments {
        __optional_destruct_base_CodeStubArguments_1::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_CodeStubArguments::__construct_Function_ptr_ref_4294(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_CodeStubArguments::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Object {
    // [optional.observe]
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const TNode_Object {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_Object::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn op_deref_const(this: *const Self) -> *const TNode_Smi {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_Smi::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_TNode_JSAny {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const TNode_JSAny {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_JSAny::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut PrototypeCheckAssembler_DescriptorIndexNameValue {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_DescriptorIndexNameValue::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_AllocationSite {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_AllocationSite {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_AllocationSite::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_FixedArray {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_FixedArray {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_FixedArray::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Float64T {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_Float64T {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_Float64T::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_HeapObject {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_HeapObject {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_HeapObject::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Int32T {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_Int32T {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_Int32T::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_IntPtrT {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_IntPtrT {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_IntPtrT::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_JSReceiver {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_JSReceiver {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_JSReceiver::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Map {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_Map {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_Map::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_NativeContext {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_NativeContext {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_NativeContext::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_Smi {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_Smi::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_UintPtrT {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TNode_UintPtrT {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TNode_UintPtrT::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_BytecodeHandlerData {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut BytecodeHandlerData {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_BytecodeHandlerData::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_CodeStubArguments {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut CodeStubArguments {
        rt::check!(__optional_storage_base_CodeStubArguments::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_CodeStubArguments::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_BuiltinComponent {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut BuiltinComponent {
        rt::check!(__optional_storage_base_BuiltinComponent::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_BuiltinComponent::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_IntPtrT {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const TNode_IntPtrT {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_TNode_IntPtrT::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Map {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const TNode_Map {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_TNode_Map::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const TNode_Smi {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_TNode_Smi::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_TNode_JSAny {
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const TNode_JSAny {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_TNode_JSAny::__get_const(&raw const (*this).base.base.base.base.base)
    }
}

impl optional_RootIndex {
    #[inline]
    pub unsafe fn __Cr_value_c2598(this: *mut Self) -> *mut RootIndex {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_RootIndex::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_BoolT {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut TNode_BoolT {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_TNode_BoolT::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Float64T {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut TNode_Float64T {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_TNode_Float64T::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_Uint32T {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut TNode_Uint32T {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_TNode_Uint32T::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TNode_JSAny {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut TNode_JSAny {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_TNode_JSAny::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_RootIndex {
    #[inline]
    pub unsafe fn __Cr_value_717f8(this: *mut Self) -> *mut RootIndex {
        if !(*this).base.base.base.base.base.has_value() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_RootIndex::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_AllocationSite {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_BoolT {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_FixedArray {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_Float64T {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_HeapObject {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_Int32T {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_IntPtrT {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_Map {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_NativeContext {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_Uint32T {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}

impl optional_TNode_JSAny {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.base.base.base.base.base.has_value() }
}
