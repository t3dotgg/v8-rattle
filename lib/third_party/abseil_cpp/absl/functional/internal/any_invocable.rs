// Copyright 2022 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// Implementation details for `absl::AnyInvocable`
//
// From third_party/abseil-cpp/absl/functional/internal/any_invocable.h

use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::lib::__functional::invoke::{
    __Cr_invoke_Lambda_Lambda_ref_28_70d15, __Cr_invoke_Lambda_Lambda_ref_28_a6385,
    __Cr_invoke_Lambda_Lambda_ref_28_cc36d, __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_093ae,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_0fad0,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_12a5c,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_2ad78,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_2c035,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_5cad3,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_70a3b,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_71cc4,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_72c5c,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_7ec62,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_7ec8d,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_867d4,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_9482a,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_a0d0c,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_bb3e1,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_d372b,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_d89d1,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_dfb4d,
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_fd441, invoke_Lambda_ref_6f9b,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    unique_ptr_FuzzTestFuzzer, unique_ptr_void_TrivialDeleter,
};
use crate::test_::unittests::copies::lib::__new::launder::{
    __Cr_launder_Lambda_Lambda_ptr_28_320bd, __Cr_launder_Lambda_Lambda_ptr_28_3afc6,
    __Cr_launder_Lambda_Lambda_ptr_28_6a4ff,
};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_const_string;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245, FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076,
    FuzzTestFuzzerImpl_RunOneInput_Lambda, Runtime_ctor_Lambda_244,
};

// An implementation of std::invoke_r of C++23.
pub unsafe fn InvokeR_5b69(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_d372b(f, args)
}

pub unsafe fn InvokeR_1993(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_12a5c(f, args)
}

pub unsafe fn InvokeR_aa21(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_0fad0(f, args)
}

pub unsafe fn InvokeR_7774(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_093ae(f, args)
}

pub unsafe fn InvokeR_7d53(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_d89d1(f, args)
}

pub unsafe fn InvokeR_9563(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_71cc4(f, args)
}

pub unsafe fn InvokeR_6896(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_70a3b(f, args)
}

pub unsafe fn InvokeR_7d2d(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_867d4(f, args)
}

pub unsafe fn InvokeR_bbc7(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_2ad78(f, args)
}

pub unsafe fn InvokeR_e5be(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_2c035(f, args)
}

pub unsafe fn InvokeR_b0c4(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_fd441(f, args)
}

pub unsafe fn InvokeR_c2af(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_9482a(f, args)
}

pub unsafe fn InvokeR_f946(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_dfb4d(f, args)
}

pub unsafe fn InvokeR_ef05(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_7ec8d(f, args)
}

pub unsafe fn InvokeR_e8cf(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_7ec62(f, args)
}

pub unsafe fn InvokeR_d02d(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_72c5c(f, args)
}

pub unsafe fn InvokeR_c871(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_5cad3(f, args)
}

pub unsafe fn InvokeR_22fc(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_bb3e1(f, args)
}

pub unsafe fn InvokeR_490d(
    f: *const RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
    args: *const FuzzTest,
) -> unique_ptr_FuzzTestFuzzer {
    __Cr_invoke_Lambda_ref_FuzzTest_ref_Lambda_ref_FuzzTest_ref_28_a0d0c(f, args)
}

pub unsafe fn internal_any_invocable_InvokeR_void_Lambda_Lambda_ref_117_79d2b(
    f: *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076,
) {
    __Cr_invoke_Lambda_Lambda_ref_28_a6385(f);
}

pub unsafe fn internal_any_invocable_InvokeR_void_Lambda_Lambda_ref_117_bddd2(
    f: *mut FuzzTestFuzzerImpl_RunOneInput_Lambda,
) {
    __Cr_invoke_Lambda_Lambda_ref_28_cc36d(f);
}

pub unsafe fn internal_any_invocable_InvokeR_void_Lambda_Lambda_ref_117_774d2(
    f: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245,
) {
    __Cr_invoke_Lambda_Lambda_ref_28_70d15(f);
}

pub unsafe fn InvokeR_void_Lambda_ref_f25d(
    f: *const Runtime_ctor_Lambda_244,
    args: string_view,
    args_3: Span_const_string,
) {
    invoke_Lambda_ref_6f9b(f, args, args_3);
}

// A discriminator when calling the "manager" function that describes operation
// type-erased operation should be invoked.
//
// "dispose" specifies that the manager should perform a destroy.
//
// "relocate_from_to" specifies that the manager should perform a move.
//
// "relocate_from_to_and_query_rust" is identical to "relocate_from_to" for C++
// managers, but instructs Rust managers to perform a special operation that
// can be detected by the caller.
pub type FunctionToCall = u8;
pub mod function_to_call {
    pub const dispose: u8 = 0;
    pub const relocate_from_to: u8 = 1;
    pub const relocate_from_to_and_query_rust: u8 = 2;
}

// The portion of `AnyInvocable` state that contains either a pointer to the
// target object or the object itself in local storage
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct TypeErasedState {
    pub remote: TypeErasedState_Struct,
}

impl TypeErasedState {
    // Local-storage for the type-erased object when small and trivial enough
    #[inline(always)]
    pub unsafe fn storage(&self) -> *mut [u8; 16] { &raw const *self as *mut [u8; 16] }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeErasedState_Struct {
    // A pointer to the type-erased object when remotely stored
    pub target: *mut rt::c_void,
    // The size of the object for `RemoteManagerTrivial`
    pub size: usize,
}

// A typed accessor for the object in `TypeErasedState` storage
pub unsafe fn internal_any_invocable_ObjectInLocalStorage_Lambda_TypeErasedState_ptr_188_44a6d(
    state: *mut TypeErasedState,
) -> *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076 {
    // We launder here because the storage may be reused with the same type.
    __Cr_launder_Lambda_Lambda_ptr_28_320bd((*state).storage() as *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076)
}

pub unsafe fn internal_any_invocable_ObjectInLocalStorage_Lambda_TypeErasedState_ptr_188_22b58(
    state: *mut TypeErasedState,
) -> *mut FuzzTestFuzzerImpl_RunOneInput_Lambda {
    // We launder here because the storage may be reused with the same type.
    __Cr_launder_Lambda_Lambda_ptr_28_6a4ff((*state).storage() as *mut FuzzTestFuzzerImpl_RunOneInput_Lambda)
}

pub unsafe fn internal_any_invocable_ObjectInLocalStorage_Lambda_TypeErasedState_ptr_188_afef8(
    state: *mut TypeErasedState,
) -> *mut Runtime_ctor_Lambda_244 {
    // We launder here because the storage may be reused with the same type.
    __Cr_launder_Lambda_Lambda_ptr_28_3afc6((*state).storage() as *mut Runtime_ctor_Lambda_244)
}

// The manager that is used when AnyInvocable is empty
#[inline]
pub unsafe fn EmptyManager(p1: FunctionToCall, p2: *mut TypeErasedState, p3: *mut TypeErasedState) {}

// The manager that is used when a target function is in local storage and is
// a trivially copyable type.
#[inline]
pub unsafe fn LocalManagerTrivial(p1: FunctionToCall, from: *mut TypeErasedState, to: *mut TypeErasedState) {
    // This single statement without branching handles both possible operations.
    //
    // For FunctionToCall::dispose, "from" and "to" point to the same state, and
    // so this assignment logically would do nothing.
    //
    // Note: Correctness here relies on http://wg21.link/p0593, which has only
    // become standard in C++20, though implementations do not break it in
    // practice for earlier versions of C++.
    //
    // The correct way to do this without that paper is to first placement-new a
    // default-constructed T in "to->storage" prior to the memmove, but doing so
    // requires a different function to be created for each T that is stored
    // locally, which can cause unnecessary bloat and be less cache friendly.
    *to = *from;
}

// The invoker that is used when a target function is in local storage
// Note: QualTRef here is the target function type along with cv and reference
// qualifiers that must be used when calling the function.
pub unsafe fn internal_any_invocable_LocalInvoker_0_void_Lambda_ref_TypeErasedState_ptr_266_34542(
    state: *mut TypeErasedState,
) {
    let f: *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076 =
        internal_any_invocable_ObjectInLocalStorage_Lambda_TypeErasedState_ptr_188_44a6d(state);
    internal_any_invocable_InvokeR_void_Lambda_Lambda_ref_117_79d2b(f);
}

pub unsafe fn internal_any_invocable_LocalInvoker_0_void_Lambda_ref_TypeErasedState_ptr_266_577b8(
    state: *mut TypeErasedState,
) {
    let f: *mut FuzzTestFuzzerImpl_RunOneInput_Lambda =
        internal_any_invocable_ObjectInLocalStorage_Lambda_TypeErasedState_ptr_188_22b58(state);
    internal_any_invocable_InvokeR_void_Lambda_Lambda_ref_117_bddd2(f);
}

pub unsafe fn LocalInvoker_0_void_2931_plain(
    p0: *mut TypeErasedState,
    p1: *mut string_view,
    p2: *mut Span_const_string,
) {
    LocalInvoker_0_void_2931(p0, *p1, *p2)
}

pub unsafe fn LocalInvoker_0_void_2931(state: *mut TypeErasedState, args: string_view, args_3: Span_const_string) {
    let f: *mut Runtime_ctor_Lambda_244 =
        internal_any_invocable_ObjectInLocalStorage_Lambda_TypeErasedState_ptr_188_afef8(state);
    InvokeR_void_Lambda_ref_f25d(f, args, args_3);
}

// The manager that is used when a target function is in remote storage and it
// has a trivial destructor
#[inline]
pub unsafe fn RemoteManagerTrivial(operation: FunctionToCall, from: *mut TypeErasedState, to: *mut TypeErasedState) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote = (*from).remote;
            return;
        }
        function_to_call::dispose => {
            rt::operator_delete((*from).remote.target);
            return;
        }
        _ => {}
    }
    rt::trap()
}

// The manager that is used when a target function is in remote storage and the
// destructor of the type is not trivial
pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_821ba(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_cb89e(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_01fe1(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_0e599(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_5be5f(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_f45bd(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_f47c6(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_f2525(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_6f948(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_bd9d1(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_019bc(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_1bd0d(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_c9388(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_54705(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_31081(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_0f011(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_b33a2(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_bb8ce(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

pub unsafe fn internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_2649b(
    operation: FunctionToCall,
    from: *mut TypeErasedState,
    to: *mut TypeErasedState,
) {
    match operation {
        function_to_call::relocate_from_to | function_to_call::relocate_from_to_and_query_rust => {
            // NOTE: Requires that the left-hand operand is already empty.
            (*to).remote.target = (*from).remote.target;
            return;
        }
        function_to_call::dispose => {
            if !((*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda).is_null() {
                RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda::dtor(
                    (*from).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
                );
                rt::operator_delete((*from).remote.target);
            }
            return;
        }
        _ => {}
    }
    rt::trap()
}

// The invoker that is used when a target function is in remote storage
pub unsafe fn RemoteInvoker_0_e65c(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda;
    InvokeR_5b69(f, args)
}

pub unsafe fn RemoteInvoker_0_3cee(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda;
    InvokeR_1993(f, args)
}

pub unsafe fn RemoteInvoker_0_cd88(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda;
    InvokeR_aa21(f, args)
}

pub unsafe fn RemoteInvoker_0_8c0d(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda;
    InvokeR_7774(f, args)
}

pub unsafe fn RemoteInvoker_0_b655(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda;
    InvokeR_7d53(f, args)
}

pub unsafe fn RemoteInvoker_0_16a2(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda;
    InvokeR_9563(f, args)
}

pub unsafe fn RemoteInvoker_0_306d(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda;
    InvokeR_6896(f, args)
}

pub unsafe fn RemoteInvoker_0_9ead(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda;
    InvokeR_7d2d(f, args)
}

pub unsafe fn RemoteInvoker_0_a0bc(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda;
    InvokeR_bbc7(f, args)
}

pub unsafe fn RemoteInvoker_0_0288(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda;
    InvokeR_e5be(f, args)
}

pub unsafe fn RemoteInvoker_0_dfc3(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda;
    InvokeR_b0c4(f, args)
}

pub unsafe fn RemoteInvoker_0_51da(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda;
    InvokeR_c2af(f, args)
}

pub unsafe fn RemoteInvoker_0_77f5(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda;
    InvokeR_f946(f, args)
}

pub unsafe fn RemoteInvoker_0_dc3d(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda;
    InvokeR_ef05(f, args)
}

pub unsafe fn RemoteInvoker_0_3cbe(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda;
    InvokeR_e8cf(f, args)
}

pub unsafe fn RemoteInvoker_0_514a(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda;
    InvokeR_d02d(f, args)
}

pub unsafe fn RemoteInvoker_0_7aff(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda;
    InvokeR_c871(f, args)
}

pub unsafe fn RemoteInvoker_0_de04(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda;
    InvokeR_22fc(f, args)
}

pub unsafe fn RemoteInvoker_0_648f(state: *mut TypeErasedState, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
    let f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda =
        (*state).remote.target as *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda;
    InvokeR_490d(f, args)
}

pub unsafe fn RemoteInvoker_0_void_Lambda_ref(state: *mut TypeErasedState) {
    let f: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245 =
        (*state).remote.target as *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245;
    internal_any_invocable_InvokeR_void_Lambda_Lambda_ref_117_774d2(f);
}

// A constructor name-tag used with CoreImpl (below) to request the
// conversion-constructor. QualDecayedTRef is the decayed-type of the object to
// wrap, along with the cv and reference qualifiers that must be applied when
// performing an invocation of the wrapped object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_33642 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_504e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_8fac6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_d33ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_10181 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_8a5de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_58e0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_2412e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_64991 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_0fcbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_0189d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_04d69 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_5480d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_f2cbd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_15844 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_e237d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_211c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_1fdb0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_9f1fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_75587 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_5b271 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_e5f2e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_TypedConversionConstruct_Lambda_ref_cfd08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrivialDeleter {
    pub size_: usize,
}

impl TrivialDeleter {
    #[inline]
    pub unsafe fn new(size: usize) -> Self { Self { size_: size } }

    #[inline]
    pub unsafe fn call(self, target: *mut rt::c_void) { rt::operator_delete(target); }
}

// A helper base class for all core operations of AnyInvocable that do not
// depend on the cv/ref qualifiers of the function type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoreImpl_0_9a01 {
    pub state_: TypeErasedState,
    pub manager_: Option<unsafe fn(FunctionToCall, *mut TypeErasedState, *mut TypeErasedState)>,
    pub invoker_: Option<unsafe fn(*mut TypeErasedState, *const FuzzTest) -> unique_ptr_FuzzTestFuzzer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoreImpl_0_void_ce91 {
    pub state_: TypeErasedState,
    pub manager_: Option<unsafe fn(FunctionToCall, *mut TypeErasedState, *mut TypeErasedState)>,
    pub invoker_: Option<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span_const_string)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CoreImpl_0_void {
    pub state_: TypeErasedState,
    pub manager_: Option<unsafe fn(FunctionToCall, *mut TypeErasedState, *mut TypeErasedState)>,
    pub invoker_: Option<unsafe fn(*mut TypeErasedState)>,
}

impl CoreImpl_0_9a01 {
    // Note: QualDecayedTRef here includes the cv-ref qualifiers associated with
    // the invocation of the Invocable. The unqualified type is the target object
    // type to be stored.
    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__d8165(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_d33ad,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_4e424(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__973cb(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_10181,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f2e90(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__3f3cd(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_8a5de,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_4b4be(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__82d13(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_58e0f,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_45bb2(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__751da(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_2412e,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_df5f6(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__2589c(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_64991,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_df3a1(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__61306(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_0fcbe,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f9662(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__624e6(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_0189d,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_55adf(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__188c6(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_04d69,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_848ac(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__a0fc4(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_5480d,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_4490f(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__8e25b(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_f2cbd,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_a099b(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__04519(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_15844,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f380c(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__c55a9(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_e237d,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_ab720(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__1d86f(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_211c3,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_dc694(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__dbba9(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_1fdb0,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_93b76(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__3c558(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_9f1fa,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f14e8(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__90ee1(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_75587,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_082d6(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__45e8b(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_5b271,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_726d4(&raw mut this, f);
        this
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__b9aba(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_e5f2e,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_91ed7(&raw mut this, f);
        this
    }
}

impl CoreImpl_0_void_ce91 {
    #[inline]
    pub unsafe fn ctor_Lambda_ref_Lambda(
        this: *mut Self,
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_cfd08,
        f: *mut Runtime_ctor_Lambda_244,
    ) {
        Self::InitializeStorage_Lambda_ref_Lambda(this, f);
    }
}

impl CoreImpl_0_void {
    #[inline]
    pub unsafe fn internal_any_invocable_ctor_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__c253b(
        this: *mut Self,
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_33642,
        f: *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076,
    ) {
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f21a5(this, f);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_ctor_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__a4deb(
        this: *mut Self,
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_504e7,
        f: *mut FuzzTestFuzzerImpl_RunOneInput_Lambda,
    ) {
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_d4820(this, f);
    }

    #[inline]
    pub unsafe fn new_Lambda_ref_Lambda(
        p1: internal_any_invocable_TypedConversionConstruct_Lambda_ref_8fac6,
        f: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245,
    ) -> Self {
        let mut this = Self { state_: rt::room!(TypeErasedState), manager_: None, invoker_: None };
        Self::internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_16eab(&raw mut this, f);
        this
    }
}

impl CoreImpl_0_9a01 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        rt::known((*other).manager_)(
            function_to_call::relocate_from_to,
            &raw mut (*other).state_,
            &raw mut (*this).state_,
        );
        (*this).manager_ = (*other).manager_;
        (*this).invoker_ = (*other).invoker_;
        (*other).manager_ = Some(EmptyManager);
        (*other).invoker_ = None;
    }
}

impl CoreImpl_0_void_ce91 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        rt::known((*other).manager_)(
            function_to_call::relocate_from_to,
            &raw mut (*other).state_,
            &raw mut (*this).state_,
        );
        (*this).manager_ = (*other).manager_;
        (*this).invoker_ = (*other).invoker_;
        (*other).manager_ = Some(EmptyManager);
        (*other).invoker_ = None;
    }
}

impl CoreImpl_0_9a01 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::known((*this).manager_)(function_to_call::dispose, &raw mut (*this).state_, &raw mut (*this).state_);
    }
}

impl CoreImpl_0_void_ce91 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::known((*this).manager_)(function_to_call::dispose, &raw mut (*this).state_, &raw mut (*this).state_);
    }
}

impl CoreImpl_0_void {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::known((*this).manager_)(function_to_call::dispose, &raw mut (*this).state_, &raw mut (*this).state_);
    }
}

impl CoreImpl_0_9a01 {
    // Use local (inline) storage for applicable target object types.
    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_93b76(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_8e261(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_e65c);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_df3a1(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_5ad80(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_3cee);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f380c(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_8565a(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_cd88);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_dc694(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_c7f4f(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_8c0d);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_91ed7(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_7105a(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_b655);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f9662(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_5ee32(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_16a2);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f2e90(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_811d8(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_306d);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_4490f(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_c930d(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_9ead);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_848ac(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_384de(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_a0bc);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_ab720(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_02f74(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_0288);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f14e8(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_bf236(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_dfc3);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_4e424(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_340bc(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_51da);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_45bb2(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_57852(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_77f5);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_726d4(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_85534(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_dc3d);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_55adf(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_b01f7(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_3cbe);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_4b4be(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_d15b4(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_514a);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_082d6(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_c3acf(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_7aff);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_df5f6(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_a5b26(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_de04);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_a099b(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
    ) {
        Self::internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_544e9(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_648f);
    }
}

impl CoreImpl_0_void_ce91 {
    #[inline]
    pub unsafe fn InitializeStorage_Lambda_ref_Lambda(this: *mut Self, args: *mut Runtime_ctor_Lambda_244) {
        rt::new_at((*this).state_.storage() as *mut Runtime_ctor_Lambda_244, *args);
        (*this).invoker_ = Some(LocalInvoker_0_void_2931_plain);
        // We can simplify our manager if we know the type is trivially copyable.
        (*this).manager_ = Some(LocalManagerTrivial);
    }
}

impl CoreImpl_0_void {
    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_f21a5(
        this: *mut Self,
        args: *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076,
    ) {
        rt::new_at((*this).state_.storage() as *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076, *args);
        (*this).invoker_ = Some(internal_any_invocable_LocalInvoker_0_void_Lambda_ref_TypeErasedState_ptr_266_34542);
        // We can simplify our manager if we know the type is trivially copyable.
        (*this).manager_ = Some(LocalManagerTrivial);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_d4820(
        this: *mut Self,
        args: *mut FuzzTestFuzzerImpl_RunOneInput_Lambda,
    ) {
        rt::new_at((*this).state_.storage() as *mut FuzzTestFuzzerImpl_RunOneInput_Lambda, *args);
        (*this).invoker_ = Some(internal_any_invocable_LocalInvoker_0_void_Lambda_ref_TypeErasedState_ptr_266_577b8);
        // We can simplify our manager if we know the type is trivially copyable.
        (*this).manager_ = Some(LocalManagerTrivial);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeStorage_Lambda_ref_Lambda_Lambda_ref_510_16eab(
        this: *mut Self,
        args: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245,
    ) {
        Self::InitializeRemoteManager_Lambda_Lambda(this, args);
        // This is set after everything else in case an exception is thrown in an
        // earlier step of the initialization.
        (*this).invoker_ = Some(RemoteInvoker_0_void_Lambda_ref);
    }
}

impl CoreImpl_0_9a01 {
    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_8e261(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_821ba,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_5ad80(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_cb89e,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_8565a(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_01fe1,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_c7f4f(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_0e599,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_7105a(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_5be5f,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_5ee32(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_f45bd,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_811d8(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_f47c6,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_c930d(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_f2525,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_384de(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_6f948,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_02f74(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_bd9d1,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_bf236(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_019bc,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_340bc(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_1bd0d,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_57852(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_c9388,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_85534(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_54705,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_b01f7(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_31081,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_d15b4(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_0f011,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_c3acf(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_b33a2,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_a5b26(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_bb8ce,
        );
    }

    #[inline]
    pub unsafe fn internal_any_invocable_InitializeRemoteManager_Lambda_Lambda_Lambda_ref_531_544e9(
        this: *mut Self,
        args: *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
    ) {
        let p_1 = rt::operator_new(size_of::<RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda>())
            as *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda;
        RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda::ctor(p_1, args);
        (*this).state_.remote.target = p_1 as *mut rt::c_void;
        (*this).manager_ = Some(
            internal_any_invocable_RemoteManagerNontrivial_Lambda_FunctionToCall_TypeErasedState_ptr_TypeErasedSt_2649b,
        );
    }
}

impl CoreImpl_0_void {
    #[inline]
    pub unsafe fn InitializeRemoteManager_Lambda_Lambda(
        this: *mut Self,
        args: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245,
    ) {
        {
            // unique_ptr is used for exception-safety in case construction throws.
            let mut uninitialized_target = unique_ptr_void_TrivialDeleter::new_TrivialDeleter_0(
                rt::operator_new(size_of::<FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245>()),
                TrivialDeleter::new(size_of::<FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245>()),
            );
            let _uninitialized_target = rt::guard(&raw mut uninitialized_target);
            rt::new_at(uninitialized_target.get() as *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245, *args);
            (*this).state_.remote.target = unique_ptr_void_TrivialDeleter::release(&raw mut uninitialized_target);
            (*this).state_.remote.size = size_of::<FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245>();
            (*this).manager_ = Some(RemoteManagerTrivial);
        }
    }
}

// A constructor name-tag used with Impl to request the
// conversion-constructor
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConversionConstruct {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_Impl_fn_13f61 {
    pub base: CoreImpl_0_9a01,
}

impl internal_any_invocable_Impl_fn_13f61 {
    #[inline]
    pub unsafe fn ExtractInvoker(
        this: *const Self,
    ) -> Option<unsafe fn(*mut TypeErasedState, *const FuzzTest) -> unique_ptr_FuzzTestFuzzer> {
        let invoker = (*this).base.invoker_;
        invoker
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        CoreImpl_0_9a01::ctor(this as *mut CoreImpl_0_9a01, p1 as *mut CoreImpl_0_9a01);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_25bb3(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__dbba9(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_1fdb0), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_1fd6c(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__2589c(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_64991), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_98d95(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__04519(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_15844), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_15d2d(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__1d86f(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_211c3), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_b6273(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__b9aba(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_e5f2e), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_67078(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__61306(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_0fcbe), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_fc560(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__973cb(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_10181), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_f29e7(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__a0fc4(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_5480d), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_ce317(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__188c6(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_04d69), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_4f7b4(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__c55a9(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_e237d), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_30842(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__3c558(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_9f1fa), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_91b64(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__d8165(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_d33ad), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_ea0f5(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__82d13(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_58e0f), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_6cfde(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__45e8b(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_5b271), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_ae4f9(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__624e6(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_0189d), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_5041b(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__3f3cd(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_8a5de), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_57e73(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__90ee1(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_75587), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_50df3(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__751da(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_2412e), f) }
    }

    #[inline]
    pub unsafe fn internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_d2fef(
        p1: ConversionConstruct,
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
    ) -> Self {
        Self { base: CoreImpl_0_9a01::internal_any_invocable_new_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__8e25b(rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_f2cbd), f) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, args: *const FuzzTest) -> unique_ptr_FuzzTestFuzzer {
        rt::known(Self::ExtractInvoker(this))(&raw const (*this).base.state_ as *mut TypeErasedState, args)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CoreImpl_0_9a01::dtor(this as *mut CoreImpl_0_9a01); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_Impl_fn_31523 {
    pub base: CoreImpl_0_void_ce91,
}

impl internal_any_invocable_Impl_fn_31523 {
    #[inline]
    pub unsafe fn ExtractInvoker(
        this: *const Self,
    ) -> Option<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span_const_string)> {
        let invoker = (*this).base.invoker_;
        invoker
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        CoreImpl_0_void_ce91::ctor(this as *mut CoreImpl_0_void_ce91, p1 as *mut CoreImpl_0_void_ce91);
    }

    #[inline]
    pub unsafe fn ctor_Lambda(this: *mut Self, p1: ConversionConstruct, f: *mut Runtime_ctor_Lambda_244) {
        CoreImpl_0_void_ce91::ctor_Lambda_ref_Lambda(
            this as *mut CoreImpl_0_void_ce91,
            rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_cfd08),
            f,
        );
    }

    #[inline]
    pub unsafe fn call(this: *const Self, mut args: string_view, mut args_2: Span_const_string) {
        rt::known(Self::ExtractInvoker(this))(
            &raw const (*this).base.state_ as *mut TypeErasedState,
            &raw mut args,
            &raw mut args_2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CoreImpl_0_void_ce91::dtor(this as *mut CoreImpl_0_void_ce91); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_any_invocable_Impl_fn_53605 {
    pub base: CoreImpl_0_void,
}

impl internal_any_invocable_Impl_fn_53605 {
    #[inline]
    pub unsafe fn ExtractInvoker(this: *mut Self) -> Option<unsafe fn(*mut TypeErasedState)> {
        let invoker = (*this).base.invoker_;
        invoker
    }

    #[inline]
    pub unsafe fn internal_any_invocable_ctor_Lambda_ConversionConstruct_Lambda_ref_772_76297(
        this: *mut Self,
        p1: ConversionConstruct,
        f: *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076,
    ) {
        CoreImpl_0_void::internal_any_invocable_ctor_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__c253b(this as *mut CoreImpl_0_void, rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_33642), f);
    }

    #[inline]
    pub unsafe fn internal_any_invocable_ctor_Lambda_ConversionConstruct_Lambda_ref_772_9eeb7(
        this: *mut Self,
        p1: ConversionConstruct,
        f: *mut FuzzTestFuzzerImpl_RunOneInput_Lambda,
    ) {
        CoreImpl_0_void::internal_any_invocable_ctor_Lambda_ref_Lambda_TypedConversionConstruct_Lambda_ref_Lambda_ref__a4deb(this as *mut CoreImpl_0_void, rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_504e7), f);
    }

    #[inline]
    pub unsafe fn new_Lambda(p1: ConversionConstruct, f: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245) -> Self {
        Self {
            base: CoreImpl_0_void::new_Lambda_ref_Lambda(
                rt::zeroed!(internal_any_invocable_TypedConversionConstruct_Lambda_ref_8fac6),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) { rt::known(Self::ExtractInvoker(this))(&raw mut (*this).base.state_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CoreImpl_0_void::dtor(this as *mut CoreImpl_0_void); }
}
