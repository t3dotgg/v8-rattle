// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_fn_01326, __Cr_function_fn_12ddf, __Cr_function_fn_42d1d,
    __Cr_function_fn_54b69, __Cr_function_fn_66bd4, __Cr_function_fn_7fdfb, __Cr_function_fn_83bf0,
    __Cr_function_fn_9cf59, __Cr_function_fn_9d78a, __Cr_function_fn_d0930, __Cr_function_fn_dc6de,
    __Cr_function_fn_f4560, __Cr_function_fn_f97b0, __function___policy_func_fn_09693,
    __function___policy_func_fn_2857b, __function___policy_func_fn_2b223, __function___policy_func_fn_4005b,
    __function___policy_func_fn_47b81, __function___policy_func_fn_55a87, __function___policy_func_fn_8f259,
    __function___policy_func_fn_9eace, __function___policy_func_fn_acb45, __function___policy_func_fn_be504,
    __function___policy_func_fn_d3f08, __function___policy_func_fn_e53eb, __function___policy_func_fn_eaecd,
    __function___policy_func_fn_f7572, __is_null, __policy, __policy_func, __policy_storage,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::typeinfo::type_info;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver_Observation, ObservableNodeState};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::JSAny;
use crate::test_::cctest::copies::lib::__type_traits::invoke::{
    __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_8ea9e, __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_d709a,
    __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_2f686, __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_67d6f,
    __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_81d2b, __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_d2134,
    __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_f1b9a, __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_208bf,
    __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_29e00, __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2a310,
    __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2dc62, __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_f49ea,
    __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_1ef03, __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_68cab,
    __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_79f72, __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_0e4b7,
    __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_33047, __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_3315a,
    __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_558e3, __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_c9e56,
    __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_fe3ec, __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_6b310,
    __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_bf044, __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_c6508,
    __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_0d69b, __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_17c38,
    __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_295c9, __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_7c1db,
    __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_a0907, __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_b7381,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02c9e, __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_4ba1f,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_cbcd0,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_03838,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_2c1c1,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_35f3a,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_459c9,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_66bbd,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_6fb30,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_75a9a,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_7b365,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_92f5f,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_a158f,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_c9767,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_cdc3e,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e87cc,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e938a,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_f5f3c, __invoke_r_0285,
    __invoke_r_2652, __invoke_r_64ff, __invoke_r_MaybeLocal_Value_fn_ref, __invoke_r_Observation_7445,
    __invoke_r_TNode_Smi_Lambda_ref, __invoke_r_b50f, __invoke_r_c4da, __invoke_r_d885, __invoke_r_e579,
    __invoke_r_f098, __invoke_r_void_Lambda_ref_7ecb, __invoke_r_void_Lambda_ref_893b,
    __invoke_r_void_Lambda_ref_TNode_IntPtrT, __invoke_r_void_Lambda_ref_TNode_JSAny, __invoke_r_void_Lambda_ref_abc4,
    __invoke_r_void_Lambda_ref_aebf, __invoke_r_void_Lambda_ref_aee8, __invoke_r_void_Lambda_ref_cc3f,
    __invoke_r_void_Lambda_ref_const_Node_ptr, __invoke_r_void_Lambda_ref_e522, __invoke_r_void_ptr_Lambda_ref,
};
use crate::test_::cctest::test_api::{
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102, TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123, TestFastApiCallsString_Lambda_30931,
    TestFastApiCallsString_Lambda_30934, TestFastApiCallsString_Lambda_30936, TestFastApiCallsString_Lambda_30937,
    TestFastApiCallsString_Lambda_30939, TestFastApiCallsString_Lambda_30941, TestFastApiCallsString_Lambda_30943,
    TestFastApiCallsString_Lambda_30945, TestFastApiCallsString_Lambda_30947, TestFastApiCallsString_Lambda_30949,
    TestFastApiCallsString_Lambda_30952, TestFastApiCallsString_Lambda_30954, TestFastApiCallsString_Lambda_30956,
    TestFastApiCallsString_Lambda_30958, TestFastApiCallsString_Lambda_30960, TestFastApiCallsString_Lambda_30962,
    TestFastApiCallsString_Lambda_30964, TestFastApiCallsString_Lambda_30966, TestFastApiCallsString_Lambda_30968,
    TestFastApiCallsString_Lambda_30970, TestFastApiCallsString_Lambda_30975, TestFastApiCallsString_Lambda_30979,
    TestFastApiCallsString_Lambda_30983, TestFastApiCallsString_Lambda_30989, TestFastApiCallsString_Lambda_30993,
    TestFastApiCallsString_Lambda_30997, TestFastApiCallsString_Lambda_31002, TestFastApiCallsString_Lambda_31006,
    TestFastApiCallsString_Lambda_31010, TestFastApiCallsString_Lambda_31016, TestFastApiCallsString_Lambda_31020,
    TestFastApiCallsString_Lambda_31024, TestMessageGetEndColumn_Lambda, TestMessageGetEndPosition_Lambda,
    TestMessageGetLineNumber_Lambda, TestMessageGetSourceLine_Lambda, TestMessageGetSource_Lambda,
    TestMessageGetStartColumn_Lambda, TestMessageGetStartPosition_Lambda,
};
use crate::test_::cctest::test_code_stub_assembler::{
    CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda, TestAllocateNameDictionary_Lambda_2159,
    TestAllocateNameDictionary_Lambda_2162, TestAllocateOrderedHashMap_Lambda_2192,
    TestAllocateOrderedHashMap_Lambda_2195, TestAllocateOrderedHashSet_Lambda_2180,
    TestAllocateOrderedHashSet_Lambda_2183, TestAllocateOrderedNameDictionary_Lambda_2169,
    TestAllocateOrderedNameDictionary_Lambda_2172, TestArgumentsForEach_Lambda,
};
use crate::test_::cctest::test_disasm_regex_helper::{
    Lambda_72, Lambda_99, RegexParser, TestRegexParserMultiLines_Lambda_261, TestRegexParserMultiLines_Lambda_272,
    TestRegexParserMultiLines_Lambda_285, TestRegexParserSingleLines_Lambda_146, TestRegexParserSingleLines_Lambda_153,
    TestRegexParserSingleLines_Lambda_173, TestRegexParserSingleLines_Lambda_180,
    TestRegexParserSingleLines_Lambda_187, TestRegexParserSingleLines_Lambda_195,
    TestRegexParserSingleLines_Lambda_203, TestRegexParserSingleLines_Lambda_211,
    TestRegexParserSingleLines_Lambda_219, TestRegexParserSingleLines_Lambda_229,
    TestRegexParserSingleLines_Lambda_236, TestRegexParserSingleLines_Lambda_244,
};
use crate::test_::cctest::test_js_to_wasm::{
    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
};
use crate::test_::cctest::torque::test_torque::TestTestRunLazyTwice_Lambda;

pub unsafe fn __is_null_fn(__ptr: Option<unsafe fn() -> MaybeLocal<Value>>) -> bool { !__ptr.is_some() }

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_dd65f() -> *const Self { __policy___create_Lambda___policy.p() }
}

pub static __policy___create_Lambda___policy: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_9ee2c),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_8d48f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9ee2c(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_8d48f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda>(
            p0,
        )
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_2dcea(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30936;
        __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_8ea9e(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ccfe5(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30937;
        __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_d709a(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_bf9e6(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30936,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30936>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_2dcea);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30936;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30936>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_01a06(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30937,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30937>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ccfe5);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30937;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30937>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_c1ce9(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> f64> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d4ce7(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30962;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_208bf(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_f4d38(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30964;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2a310(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_c8d22(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30966;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2dc62(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_973c4(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30968;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_29e00(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_07564(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30970;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_f49ea(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_692e2(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30962,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30962>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d4ce7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30962;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30962>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_20b53(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30964,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30964>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_f4d38);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30964;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30964>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8a881(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30966,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30966>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_c8d22);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30966;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30966>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2ca4d(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30968,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30968>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_973c4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30968;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30968>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_858b9(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30970,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30970>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_07564);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30970;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30970>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_78bf0(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_11fb8(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> f32> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_5f9b0(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30952;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_67d6f(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_f1e2b(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30954;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_81d2b(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_1ef05(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30956;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_2f686(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_fe422(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30958;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_d2134(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3b2f6(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30960;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_f1b9a(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_982c8(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30952,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30952>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_5f9b0);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30952;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30952>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_eedfb(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30954,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30954>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_f1e2b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30954;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30954>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5d4a3(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30956,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30956>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_1ef05);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30956;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30956>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6c339(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30958,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30958>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_fe422);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30958;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30958>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5ab63(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30960,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30960>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3b2f6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30960;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30960>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_1efbf(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_19afc(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> i32> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_0304c(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30939;
        __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_68cab(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_5c23b(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30941;
        __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_1ef03(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_f7d94(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30943;
        __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_79f72(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_40f2a(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30939,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30939>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_0304c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30939;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30939>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2fd1a(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30941,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30941>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_5c23b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30941;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30941>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e6643(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30943,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30943>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_f7d94);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30943;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30943>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_eb2a1(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_71e33(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> isize> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ca6f8(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30975;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_558e3(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_af97f(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30979;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_c9e56(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_018b7(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30983;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_0e4b7(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_b1a44(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30989;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_33047(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_fa90a(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30993;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_fe3ec(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_c8ba9(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30997;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_3315a(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e7b69(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30975,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30975>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ca6f8);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30975;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30975>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_96c5a(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30979,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30979>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_af97f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30979;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30979>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8f9a1(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30983,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30983>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_018b7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30983;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30983>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_23fd8(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30989,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30989>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_b1a44);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30989;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30989>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_93e47(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30993,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30993>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_fa90a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30993;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30993>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_20d72(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30997,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30997>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_c8ba9);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30997;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30997>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_59923(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_8d788(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> u32> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_cb780(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30945;
        __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_c6508(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d979e(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30947;
        __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_6b310(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_91ea9(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30949;
        __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_bf044(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_88b3f(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30945,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30945>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_cb780);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30945;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30945>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c49e7(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30947,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30947>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d979e);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30947;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30947>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e1a98(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30949,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30949>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_91ea9);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30949;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30949>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_05d91(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_00c96(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d813a(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31002;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_0d69b(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_a86ca(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31006;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_295c9(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_6c3be(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31010;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_b7381(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_86370(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31016;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_7c1db(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_39c4b(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31020;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_a0907(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_420dd(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31024;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_17c38(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f1b04(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31002,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_31002>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d813a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31002;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31002>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_faa6a(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31006,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_31006>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_a86ca);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31006;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31006>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d097b(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31010,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_31010>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_6c3be);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31010;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31010>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_83508(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31016,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_31016>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_86370);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31016;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31016>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f18eb(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31020,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_31020>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_39c4b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31020;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31020>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_108ec(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31024,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_31024>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_420dd);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31024;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31024>());
        }
    }
}

impl __function___policy_func_fn_e53eb {
    #[inline]
    pub unsafe fn __call_func_fn(__buf: *const __policy_storage) -> MaybeLocal<Value> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn() -> MaybeLocal<Value>>;
        __invoke_r_MaybeLocal_Value_fn_ref(*func)
    }

    #[inline]
    pub unsafe fn __function_ctor_fn_0_fn_ref_460_26b29(
        this: *mut Self,
        __f: Option<unsafe fn() -> MaybeLocal<Value>>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null_fn(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_fn);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Option<unsafe fn() -> MaybeLocal<Value>>, __f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn() -> MaybeLocal<Value>>>())
                    as *mut Option<unsafe fn() -> MaybeLocal<Value>>,
                __f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_2b223 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Isolate_ptr_i32_450_d8daf(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle<NameDictionary> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateNameDictionary_Lambda_2162;
        __invoke_r_d885(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b9192(
        this: *mut Self,
        __f: *mut TestAllocateNameDictionary_Lambda_2162,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestAllocateNameDictionary_Lambda_2162>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Isolate_ptr_i32_450_d8daf);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestAllocateNameDictionary_Lambda_2162;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateNameDictionary_Lambda_2162>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_f7d1c(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_f7572 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Isolate_ptr_i32_450_45e9f(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle<OrderedHashMap> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashMap_Lambda_2195;
        __invoke_r_f098(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_30661(
        this: *mut Self,
        __f: *mut TestAllocateOrderedHashMap_Lambda_2195,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestAllocateOrderedHashMap_Lambda_2195>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Isolate_ptr_i32_450_45e9f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedHashMap_Lambda_2195;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashMap_Lambda_2195>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_6a97f(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_acb45 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Isolate_ptr_i32_450_b3edb(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle<OrderedHashSet> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashSet_Lambda_2183;
        __invoke_r_0285(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_439f5(
        this: *mut Self,
        __f: *mut TestAllocateOrderedHashSet_Lambda_2183,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestAllocateOrderedHashSet_Lambda_2183>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Isolate_ptr_i32_450_b3edb);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedHashSet_Lambda_2183;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashSet_Lambda_2183>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_f17fe(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_47b81 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Isolate_ptr_i32_450_6022b(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle<OrderedNameDictionary> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedNameDictionary_Lambda_2172;
        __invoke_r_c4da(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c2390(
        this: *mut Self,
        __f: *mut TestAllocateOrderedNameDictionary_Lambda_2172,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestAllocateOrderedNameDictionary_Lambda_2172>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Isolate_ptr_i32_450_6022b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedNameDictionary_Lambda_2172;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedNameDictionary_Lambda_2172>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_c1368(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_55a87 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_CodeStubAssembler_ref_TNod_790c2(
        __buf: *const __policy_storage,
        __args: *mut CodeStubAssembler,
        __args_3: TNode<IntPtrT>,
    ) -> TNode<NameDictionary> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateNameDictionary_Lambda_2159;
        __invoke_r_b50f(func, __args, __args_3)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_CodeStubAssembler_ref_TNod_8d0d6(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<NameDictionary> {
        Self::__function___call_func_Lambda___policy_storage_ptr_CodeStubAssembler_ref_TNod_790c2(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b7ce9(
        this: *mut Self,
        __f: *mut TestAllocateNameDictionary_Lambda_2159,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestAllocateNameDictionary_Lambda_2159>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_CodeStubAssembler_ref_TNod_8d0d6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestAllocateNameDictionary_Lambda_2159;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateNameDictionary_Lambda_2159>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_6dc4c(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9eace {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_CodeStubAssembler_ref_TNod_36aa7(
        __buf: *const __policy_storage,
        __args: *mut CodeStubAssembler,
        __args_3: TNode<IntPtrT>,
    ) -> TNode<OrderedHashMap> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashMap_Lambda_2192;
        __invoke_r_2652(func, __args, __args_3)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_CodeStubAssembler_ref_TNod_64a27(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedHashMap> {
        Self::__function___call_func_Lambda___policy_storage_ptr_CodeStubAssembler_ref_TNod_36aa7(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1ebd6(
        this: *mut Self,
        __f: *mut TestAllocateOrderedHashMap_Lambda_2192,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestAllocateOrderedHashMap_Lambda_2192>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_CodeStubAssembler_ref_TNod_64a27);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedHashMap_Lambda_2192;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashMap_Lambda_2192>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_896cf(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_eaecd {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_CodeStubAssembler_ref_TNod_8561f(
        __buf: *const __policy_storage,
        __args: *mut CodeStubAssembler,
        __args_3: TNode<IntPtrT>,
    ) -> TNode<OrderedHashSet> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashSet_Lambda_2180;
        __invoke_r_e579(func, __args, __args_3)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_CodeStubAssembler_ref_TNod_1c584(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedHashSet> {
        Self::__function___call_func_Lambda___policy_storage_ptr_CodeStubAssembler_ref_TNod_8561f(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_27049(
        this: *mut Self,
        __f: *mut TestAllocateOrderedHashSet_Lambda_2180,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestAllocateOrderedHashSet_Lambda_2180>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_CodeStubAssembler_ref_TNod_1c584);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedHashSet_Lambda_2180;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashSet_Lambda_2180>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_de375(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_4005b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_CodeStubAssembler_ref_TNod_9a081(
        __buf: *const __policy_storage,
        __args: *mut CodeStubAssembler,
        __args_3: TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedNameDictionary_Lambda_2169;
        __invoke_r_64ff(func, __args, __args_3)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_CodeStubAssembler_ref_TNod_af15c(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
        Self::__function___call_func_Lambda___policy_storage_ptr_CodeStubAssembler_ref_TNod_9a081(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d1a8c(
        this: *mut Self,
        __f: *mut TestAllocateOrderedNameDictionary_Lambda_2169,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestAllocateOrderedNameDictionary_Lambda_2169>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_CodeStubAssembler_ref_TNod_af15c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedNameDictionary_Lambda_2169;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedNameDictionary_Lambda_2169>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_7d574(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_d3f08 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_01d22(
        __buf: *const __policy_storage,
    ) -> TNode<Smi> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestTestRunLazyTwice_Lambda;
        __invoke_r_TNode_Smi_Lambda_ref(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c4539(
        this: *mut Self,
        __f: *mut TestTestRunLazyTwice_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestTestRunLazyTwice_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_01d22);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut TestTestRunLazyTwice_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TestTestRunLazyTwice_Lambda>()) as *mut TestTestRunLazyTwice_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_09693 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_ObservableNodeSta_ed210(
        __buf: *const __policy_storage,
        __args: *const Node,
        __args_3: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650;
        __invoke_r_Observation_7445(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_be632(
        this: *mut Self,
        __f: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_ObservableNodeSta_ed210);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650>())
                    as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_869fb(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_88a7d(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02c9e(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_68ee8(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_cbcd0(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_07507(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_4ba1f(func);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_9be58(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30931,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30931>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_869fb);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30931;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30931>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_15517(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_88a7d);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_11bf1(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_68ee8);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_27043(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_07507);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const RegexParser)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_1ab76(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_146;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_6fb30(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_2c6f6(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_153;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_7b365(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_a35b4(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_173;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e938a(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_d99d5(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_180;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_92f5f(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_f95a6(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_187;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_2c1c1(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_80c90(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_195;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_459c9(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_6c388(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_203;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_a158f(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_e4222(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_211;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_cdc3e(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_42f46(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_219;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_03838(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_9cf00(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_229;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e87cc(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_576f2(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_236;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_35f3a(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_b4933(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_244;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_f5f3c(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_68f3c(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLines_Lambda_261;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_75a9a(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_1404a(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLines_Lambda_272;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_66bbd(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_92339(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLines_Lambda_285;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_c9767(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_aa15b(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_eb989(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_be7d0(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_146,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_146>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_1ab76);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_146;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_146>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ebf08(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_153,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_153>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_2c6f6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_153;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_153>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a4166(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_173,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_173>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_a35b4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_173;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_173>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_badb3(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_180,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_180>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_d99d5);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_180;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_180>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f3148(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_187,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_187>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_f95a6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_187;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_187>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1a442(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_195,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_195>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_80c90);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_195;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_195>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_27a33(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_203,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_203>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_6c388);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_203;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_203>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a908b(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_211,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_211>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_e4222);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_211;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_211>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a4124(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_219,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_219>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_42f46);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_219;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_219>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ea15c(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_229,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_229>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_9cf00);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_229;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_229>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f4838(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_236,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_236>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_576f2);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_236;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_236>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_914ba(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_244,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserSingleLines_Lambda_244>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_b4933);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_244;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_244>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5773d(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLines_Lambda_261,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserMultiLines_Lambda_261>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_68f3c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserMultiLines_Lambda_261;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserMultiLines_Lambda_261>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_01434(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLines_Lambda_272,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserMultiLines_Lambda_272>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_1404a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserMultiLines_Lambda_272;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserMultiLines_Lambda_272>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5fc6c(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLines_Lambda_285,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestRegexParserMultiLines_Lambda_285>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_92339);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserMultiLines_Lambda_285;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserMultiLines_Lambda_285>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_861ef(this: *mut Self, __f: *mut Lambda_72) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Lambda_72>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_aa15b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Lambda_72;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Lambda_72>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_33616(this: *mut Self, __f: *mut Lambda_99) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Lambda_99>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_eb989);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Lambda_99;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Lambda_99>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_98a11(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_94e8c(
        __buf: *const __policy_storage,
        __args: *const Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647;
        __invoke_r_void_Lambda_ref_const_Node_ptr(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cc335(
        this: *mut Self,
        __f: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_94e8c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small
                as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647>());
        }
    }
}

impl __function___policy_func_fn_2857b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_8dfe7(
        __buf: *const __policy_storage,
        __args: Local<Context>,
        __args_3: Local<Message>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetLineNumber_Lambda;
        __invoke_r_void_Lambda_ref_e522(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_cda83(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_8dfe7(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_049a7(
        __buf: *const __policy_storage,
        __args: Local<Context>,
        __args_3: Local<Message>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetStartColumn_Lambda;
        __invoke_r_void_Lambda_ref_893b(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_05278(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_049a7(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_ea5bd(
        __buf: *const __policy_storage,
        __args: Local<Context>,
        __args_3: Local<Message>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetEndColumn_Lambda;
        __invoke_r_void_Lambda_ref_7ecb(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_2be49(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_ea5bd(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_eec84(
        __buf: *const __policy_storage,
        __args: Local<Context>,
        __args_3: Local<Message>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetStartPosition_Lambda;
        __invoke_r_void_Lambda_ref_aebf(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_85fbe(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_eec84(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_060d8(
        __buf: *const __policy_storage,
        __args: Local<Context>,
        __args_3: Local<Message>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetEndPosition_Lambda;
        __invoke_r_void_Lambda_ref_cc3f(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_98da5(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_060d8(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_b4f6b(
        __buf: *const __policy_storage,
        __args: Local<Context>,
        __args_3: Local<Message>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetSource_Lambda;
        __invoke_r_void_Lambda_ref_abc4(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_fc44d(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_b4f6b(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_18da3(
        __buf: *const __policy_storage,
        __args: Local<Context>,
        __args_3: Local<Message>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetSourceLine_Lambda;
        __invoke_r_void_Lambda_ref_aee8(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_20ef1(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_18da3(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f6ebe(
        this: *mut Self,
        __f: *mut TestMessageGetLineNumber_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestMessageGetLineNumber_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_cda83);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetLineNumber_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetLineNumber_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_178ff(
        this: *mut Self,
        __f: *mut TestMessageGetStartColumn_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestMessageGetStartColumn_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_05278);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetStartColumn_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetStartColumn_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b1008(
        this: *mut Self,
        __f: *mut TestMessageGetEndColumn_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestMessageGetEndColumn_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_2be49);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetEndColumn_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetEndColumn_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_76f6e(
        this: *mut Self,
        __f: *mut TestMessageGetStartPosition_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestMessageGetStartPosition_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_85fbe);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetStartPosition_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetStartPosition_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2554d(
        this: *mut Self,
        __f: *mut TestMessageGetEndPosition_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestMessageGetEndPosition_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_98da5);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetEndPosition_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetEndPosition_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0a0c5(
        this: *mut Self,
        __f: *mut TestMessageGetSource_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestMessageGetSource_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_fc44d);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetSource_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetSource_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cbd8d(
        this: *mut Self,
        __f: *mut TestMessageGetSourceLine_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestMessageGetSourceLine_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_20ef1);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetSourceLine_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetSourceLine_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_c82d9(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_be504 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_IntPtrT_ref_450_67122(
        __buf: *const __policy_storage,
        __args: TNode<IntPtrT>,
    ) {
        let func = *(*__buf).__large() as *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda;
        __invoke_r_void_Lambda_ref_TNode_IntPtrT(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_IntPtrT_ref_450_ca712(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_IntPtrT_ref_450_67122(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d5cfe(
        this: *mut Self,
        __f: *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_IntPtrT_ref_450_ca712);
        (*this).__policy_ = __policy::__function___create_Lambda_367_dd65f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda>())
                    as *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_8f259 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_JSAny_ref_450_7b7ad(
        __buf: *const __policy_storage,
        __args: TNode<JSAny>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestArgumentsForEach_Lambda;
        __invoke_r_void_Lambda_ref_TNode_JSAny(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_JSAny_ref_450_3c0e7(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_JSAny_ref_450_7b7ad(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0a88b(
        this: *mut Self,
        __f: *mut TestArgumentsForEach_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestArgumentsForEach_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_JSAny_ref_450_3c0e7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut TestArgumentsForEach_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TestArgumentsForEach_Lambda>()) as *mut TestArgumentsForEach_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_61928(
        __buf: *const __policy_storage,
    ) -> *mut rt::c_void {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30934;
        __invoke_r_void_ptr_Lambda_ref(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_941df(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30934,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TestFastApiCallsString_Lambda_30934>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_61928);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30934;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30934>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_5183e(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_d7c68(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl rt::Destroy for __Cr_function_7c2b3<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<f64>) { __Cr_function_7c2b3::<f64>::__Cr_dtor_f1175(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<f32>) { __Cr_function_7c2b3::<f32>::__Cr_dtor_e9d40(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<i32>) { __Cr_function_7c2b3::<i32>::__Cr_dtor_a6d8f(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<isize>) { __Cr_function_7c2b3::<isize>::__Cr_dtor_b096c(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<u32>) { __Cr_function_7c2b3::<u32>::__Cr_dtor_3d6fb(this) }
}

impl rt::Destroy for __Cr_function_fn_01326 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_01326) { __Cr_function_fn_01326::__Cr_dtor_d2142(this) }
}

impl rt::Destroy for __Cr_function_fn_42d1d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_42d1d) { __Cr_function_fn_42d1d::__Cr_dtor_bb542(this) }
}

impl rt::Destroy for __Cr_function_fn_66bd4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_66bd4) { __Cr_function_fn_66bd4::__Cr_dtor_e2623(this) }
}

impl rt::Destroy for __Cr_function_fn_9d78a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_9d78a) { __Cr_function_fn_9d78a::__Cr_dtor_ea48a(this) }
}

impl rt::Destroy for __Cr_function_fn_f97b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_f97b0) { __Cr_function_fn_f97b0::__Cr_dtor_cb5d7(this) }
}

impl rt::Destroy for __Cr_function_fn_54b69 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_54b69) { __Cr_function_fn_54b69::__Cr_dtor_acd3d(this) }
}

impl rt::Destroy for __Cr_function_fn_9cf59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_9cf59) { __Cr_function_fn_9cf59::__Cr_dtor_1e5c7(this) }
}

impl rt::Destroy for __Cr_function_fn_f4560 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_f4560) { __Cr_function_fn_f4560::__Cr_dtor_9550b(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *const RegexParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *const RegexParser>) {
        __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_dtor_4de45(this)
    }
}

impl rt::Destroy for __Cr_function_fn_7fdfb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_7fdfb) { __Cr_function_fn_7fdfb::__Cr_dtor_99359(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<*mut rt::c_void>) {
        __Cr_function_7c2b3::<*mut rt::c_void>::__Cr_dtor_c33a4(this)
    }
}

impl __Cr_function_7c2b3<bool> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_57bde(p1: *const Self) -> Self {
        Self {
            __f_:
                __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_new___policy_func_fn_ref_c1ce9(
                    &raw const (*p1).__f_,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_665e0(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30936,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_ctor_Lambda_0_Lambda_ref_460_bf9e6(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d8c72(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30937,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_ctor_Lambda_0_Lambda_ref_460_01a06(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_7c2b3<f64> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_52743(p1: *const Self) -> Self {
        Self {
            __f_: __policy_func::<unsafe fn(*const __policy_storage) -> f64>::__function_new___policy_func_fn_ref_78bf0(
                &raw const (*p1).__f_,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_87e2c(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30962,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f64>::__function_ctor_Lambda_0_Lambda_ref_460_692e2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9dbdd(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30964,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f64>::__function_ctor_Lambda_0_Lambda_ref_460_20b53(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b4a22(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30966,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f64>::__function_ctor_Lambda_0_Lambda_ref_460_8a881(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_32016(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30968,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f64>::__function_ctor_Lambda_0_Lambda_ref_460_2ca4d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e979c(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30970,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f64>::__function_ctor_Lambda_0_Lambda_ref_460_858b9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f1175(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f64>::__function_dtor_11fb8(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<f32> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_04f0d(p1: *const Self) -> Self {
        Self {
            __f_: __policy_func::<unsafe fn(*const __policy_storage) -> f32>::__function_new___policy_func_fn_ref_1efbf(
                &raw const (*p1).__f_,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_227da(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30952,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f32>::__function_ctor_Lambda_0_Lambda_ref_460_982c8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9603a(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30954,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f32>::__function_ctor_Lambda_0_Lambda_ref_460_eedfb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_62c8e(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30956,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f32>::__function_ctor_Lambda_0_Lambda_ref_460_5d4a3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1e181(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30958,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f32>::__function_ctor_Lambda_0_Lambda_ref_460_6c339(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8927b(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30960,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f32>::__function_ctor_Lambda_0_Lambda_ref_460_5ab63(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e9d40(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> f32>::__function_dtor_19afc(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<i32> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_7962a(p1: *const Self) -> Self {
        Self {
            __f_: __policy_func::<unsafe fn(*const __policy_storage) -> i32>::__function_new___policy_func_fn_ref_eb2a1(
                &raw const (*p1).__f_,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9c265(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30939,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> i32>::__function_ctor_Lambda_0_Lambda_ref_460_40f2a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_06173(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30941,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> i32>::__function_ctor_Lambda_0_Lambda_ref_460_2fd1a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fcc48(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30943,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> i32>::__function_ctor_Lambda_0_Lambda_ref_460_e6643(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a6d8f(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> i32>::__function_dtor_71e33(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<isize> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_37a9a(p1: *const Self) -> Self {
        Self {
            __f_:
                __policy_func::<unsafe fn(*const __policy_storage) -> isize>::__function_new___policy_func_fn_ref_59923(
                    &raw const (*p1).__f_,
                ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c679e(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30975,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> isize>::__function_ctor_Lambda_0_Lambda_ref_460_e7b69(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_33250(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30979,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> isize>::__function_ctor_Lambda_0_Lambda_ref_460_96c5a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4c081(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30983,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> isize>::__function_ctor_Lambda_0_Lambda_ref_460_8f9a1(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d060d(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30989,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> isize>::__function_ctor_Lambda_0_Lambda_ref_460_23fd8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_02b25(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30993,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> isize>::__function_ctor_Lambda_0_Lambda_ref_460_93e47(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4e441(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30997,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> isize>::__function_ctor_Lambda_0_Lambda_ref_460_20d72(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b096c(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> isize>::__function_dtor_8d788(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<u32> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_dcee7(p1: *const Self) -> Self {
        Self {
            __f_: __policy_func::<unsafe fn(*const __policy_storage) -> u32>::__function_new___policy_func_fn_ref_05d91(
                &raw const (*p1).__f_,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_09938(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30945,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> u32>::__function_ctor_Lambda_0_Lambda_ref_460_88b3f(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_dc056(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30947,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> u32>::__function_ctor_Lambda_0_Lambda_ref_460_c49e7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fcf29(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30949,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> u32>::__function_ctor_Lambda_0_Lambda_ref_460_e1a98(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3d6fb(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> u32>::__function_dtor_00c96(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<*mut rt::c_void> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_5d9fb(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage) -> *mut rt::c_void>::__function_new___policy_func_fn_ref_5183e(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f3e38(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30934,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> *mut rt::c_void>::__function_ctor_Lambda_0_Lambda_ref_460_941df(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c33a4(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> *mut rt::c_void>::__function_dtor_d7c68(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_7c2b3<usize> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_48ee2(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31002,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_ctor_Lambda_0_Lambda_ref_460_f1b04(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7d7dc(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31006,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_ctor_Lambda_0_Lambda_ref_460_faa6a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c51be(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31010,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_ctor_Lambda_0_Lambda_ref_460_d097b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4ddd8(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31016,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_ctor_Lambda_0_Lambda_ref_460_83508(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_037fc(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31020,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_ctor_Lambda_0_Lambda_ref_460_f18eb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8c1c9(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31024,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_ctor_Lambda_0_Lambda_ref_460_108ec(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_7c2b3<MaybeLocal<Value>> {
    #[inline]
    pub unsafe fn ctor_fn_void(this: *mut Self, __f: Option<unsafe fn() -> MaybeLocal<Value>>) {
        __function___policy_func_fn_e53eb::__function_ctor_fn_0_fn_ref_460_26b29(&raw mut (*this).__f_, __f);
    }
}

impl __Cr_function_fn_01326 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2268f(
        this: *mut Self,
        mut __f: TestAllocateNameDictionary_Lambda_2162,
    ) {
        __function___policy_func_fn_2b223::__function_ctor_Lambda_0_Lambda_ref_460_b9192(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d2142(this: *mut Self) {
        __function___policy_func_fn_2b223::__function_dtor_f7d1c(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_42d1d {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9107d(
        this: *mut Self,
        mut __f: TestAllocateOrderedHashMap_Lambda_2195,
    ) {
        __function___policy_func_fn_f7572::__function_ctor_Lambda_0_Lambda_ref_460_30661(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bb542(this: *mut Self) {
        __function___policy_func_fn_f7572::__function_dtor_6a97f(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_66bd4 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_79ee8(
        this: *mut Self,
        mut __f: TestAllocateOrderedHashSet_Lambda_2183,
    ) {
        __function___policy_func_fn_acb45::__function_ctor_Lambda_0_Lambda_ref_460_439f5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e2623(this: *mut Self) {
        __function___policy_func_fn_acb45::__function_dtor_f17fe(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_9d78a {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9c29c(
        this: *mut Self,
        mut __f: TestAllocateOrderedNameDictionary_Lambda_2172,
    ) {
        __function___policy_func_fn_47b81::__function_ctor_Lambda_0_Lambda_ref_460_c2390(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ea48a(this: *mut Self) {
        __function___policy_func_fn_47b81::__function_dtor_c1368(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_f97b0 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4db01(
        this: *mut Self,
        mut __f: TestAllocateNameDictionary_Lambda_2159,
    ) {
        __function___policy_func_fn_55a87::__function_ctor_Lambda_0_Lambda_ref_460_b7ce9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cb5d7(this: *mut Self) {
        __function___policy_func_fn_55a87::__function_dtor_6dc4c(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_54b69 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e2828(
        this: *mut Self,
        mut __f: TestAllocateOrderedHashMap_Lambda_2192,
    ) {
        __function___policy_func_fn_9eace::__function_ctor_Lambda_0_Lambda_ref_460_1ebd6(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_acd3d(this: *mut Self) {
        __function___policy_func_fn_9eace::__function_dtor_896cf(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_9cf59 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b9717(
        this: *mut Self,
        mut __f: TestAllocateOrderedHashSet_Lambda_2180,
    ) {
        __function___policy_func_fn_eaecd::__function_ctor_Lambda_0_Lambda_ref_460_27049(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1e5c7(this: *mut Self) {
        __function___policy_func_fn_eaecd::__function_dtor_de375(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_f4560 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_49b4f(
        this: *mut Self,
        mut __f: TestAllocateOrderedNameDictionary_Lambda_2169,
    ) {
        __function___policy_func_fn_4005b::__function_ctor_Lambda_0_Lambda_ref_460_d1a8c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9550b(this: *mut Self) {
        __function___policy_func_fn_4005b::__function_dtor_7d574(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<TNode<Smi>> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f1be2(this: *mut Self, mut __f: TestTestRunLazyTwice_Lambda) {
        __function___policy_func_fn_d3f08::__function_ctor_Lambda_0_Lambda_ref_460_c4539(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_83bf0 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_73247(
        this: *mut Self,
        mut __f: FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
    ) {
        __function___policy_func_fn_09693::__function_ctor_Lambda_0_Lambda_ref_460_be632(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4313a(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30931,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_9be58(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e994b(
        this: *mut Self,
        mut __f: TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_15517(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a7e42(
        this: *mut Self,
        mut __f: TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_11bf1(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_838f7(
        this: *mut Self,
        mut __f: TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_27043(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *const RegexParser> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_cc568(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_146,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_be7d0(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_74410(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_153,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_ebf08(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2abee(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_173,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_a4166(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_aa656(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_180,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_badb3(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2784f(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_187,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_f3148(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c2f67(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_195,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_1a442(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_906bb(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_203,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_27a33(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e6f6f(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_211,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_a908b(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_301d2(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_219,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_a4124(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3b201(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_229,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_ea15c(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a8471(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_236,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_f4838(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_16367(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_244,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_914ba(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c5b8b(
        this: *mut Self,
        mut __f: TestRegexParserMultiLines_Lambda_261,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_5773d(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_cf093(
        this: *mut Self,
        mut __f: TestRegexParserMultiLines_Lambda_272,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_01434(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4ea5a(
        this: *mut Self,
        mut __f: TestRegexParserMultiLines_Lambda_285,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_5fc6c(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a36d1(this: *mut Self, mut __f: Lambda_72) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_861ef(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_40097(this: *mut Self, mut __f: Lambda_99) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_ctor_Lambda_0_Lambda_ref_460_33616(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4de45(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *const RegexParser)>::__function_dtor_98a11(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *const Node> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f6fc9(
        this: *mut Self,
        mut __f: FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *const Node)>::__function_ctor_Lambda_0_Lambda_ref_460_cc335(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_7fdfb {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1bbf6(this: *mut Self, mut __f: TestMessageGetLineNumber_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_f6ebe(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c202f(this: *mut Self, mut __f: TestMessageGetStartColumn_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_178ff(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2c14e(this: *mut Self, mut __f: TestMessageGetEndColumn_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_b1008(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9f2f4(this: *mut Self, mut __f: TestMessageGetStartPosition_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_76f6e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_78fdf(this: *mut Self, mut __f: TestMessageGetEndPosition_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_2554d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2ee97(this: *mut Self, mut __f: TestMessageGetSource_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_0a0c5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_5096b(this: *mut Self, mut __f: TestMessageGetSourceLine_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_cbd8d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_99359(this: *mut Self) {
        __function___policy_func_fn_2857b::__function_dtor_c82d9(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_dc6de {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_81114(
        this: *mut Self,
        mut __f: CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
    ) {
        __function___policy_func_fn_be504::__function_ctor_Lambda_0_Lambda_ref_460_d5cfe(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_12ddf {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4fcd0(this: *mut Self, mut __f: TestArgumentsForEach_Lambda) {
        __function___policy_func_fn_8f259::__function_ctor_Lambda_0_Lambda_ref_460_0a88b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}
