// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/c-wasm-entry-unittest.cc

use std::ptr;
use crate::lib::functional::{Destroy_2, NewCopy_3, __policy_func, __policy_storage, function_11, function_2, function_4};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrCWasmEntryTestTestCWasmEntryArgPassingAllTypesTest,
    UniquePtrCWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest,
    UniquePtrCWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test,
    UniquePtrCWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest,
    UniquePtrCWasmEntryTestTestCWasmEntryArgPassingInt32Test,
    UniquePtrCWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::macros::bit_cast;
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImpl;
use crate::src::compiler::wasm_compiler::compile_c_wasm_entry;
use crate::src::copies::base::overflowing_math::{add_with_wraparound, mul_with_wraparound_i32};
use crate::src::execution::execution::Execution;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_opcodes::{
    EXPR_F64_ADD, EXPR_F64_CONST, EXPR_F64_CONVERT_F32, EXPR_F64_MUL, EXPR_F64_S_CONVERT_I32, EXPR_F64_S_CONVERT_I64,
    EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_MUL, EXPR_I64_S_CONVERT_F64, EXPR_LOCAL_GET,
};
use crate::test_::common::value_helper::{ValueHelper, check_double_eq};
use crate::test_::common::wasm::wasm_run_utils::{CreateSig, WasmRunnerBase, test_execution_tier};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner2, WasmRunner4};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

// We test the interface from C to compiled wasm code by generating a wasm
// function, creating a corresponding signature, compiling the c wasm entry for
// that signature, and then calling that entry using different test values.
// The result is compared against the expected result, computed from a lambda
// passed to the CWasmEntryArgTester.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester<T, U> {
    pub runner: T,
    pub expected_fn: U,
    pub sig: Ptr<CanonicalSig>,
    pub c_wasm_entry: Handle_2<Code>,
    pub wasm_code: Ptr<WasmCode>,
}

pub type CWasmEntryArgTesterF64F64 = CWasmEntryArgTester<WasmRunner2<f64, f64, f64>, function_4<f64, f64, f64>>;

impl CWasmEntryArgTesterF64F64 {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.expected_fn.destroy();
        self.runner.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: Ptr<function_4<f64, f64, f64>>,
    ) {
        self.runner.construct(test_execution_tier::TURBOFAN);
        self.m().expected_fn = function_4::new_copy(expected_fn);
        self.m().sig = WasmRunnerBase::canonicalize_sig(self.runner.create_sig_f64_f64());
        self.m().c_wasm_entry = Handle_2::<Code>::new();
        rt::scoped!(vector<u8, allocator<u8>>, code = vector::from_initializer_list(wasm_function_bytes));
        self.runner.build_str(code.data_mut(), code.data_mut().add(code.size()));
        self.m().wasm_code = self.runner.builder().get_function_code(0);
        self.m().c_wasm_entry = compile_c_wasm_entry(self.runner.isolate(), self.sig);
    }

    #[inline]
    pub unsafe fn check_call(&self, args: f64, args_2: f64) {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(self.sig) as usize));
        self.write_to_buffer_f64(packer, args, args_2);
        let wasm_call_target = get_process_wide_wasm_code_pointer_table()
            .allocate_and_initialize_entry(self.wasm_code.instruction_start(), self.wasm_code.signature_hash());
        let object_ref = DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_instance_object(
            self.runner.builder().instance_object(),
        );
        Execution::call_wasm(
            self.runner.isolate(),
            DirectHandle::from_handle(self.c_wasm_entry),
            wasm_call_target,
            object_ref,
            packer.argv(),
        );
        get_process_wide_wasm_code_pointer_table().free_entry(wasm_call_target);
        check!(!self.runner.isolate().has_exception(), c"!runner_.isolate()->has_exception()");
        packer.reset();
        // Check the result.
        let result = packer.pop::<f64>();
        let expected = self.expected_fn.call_2(args, args_2);
        check_double_eq!(expected, result, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

pub type CWasmEntryArgTesterF32 = CWasmEntryArgTester<WasmRunner<f64, f32>, function_2<f32, f64>>;

impl<ReturnType: Copy, Args0: Copy> CWasmEntryArgTester<WasmRunner<ReturnType, Args0>, function_2<Args0, ReturnType>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, Args0) -> ReturnType>: Destroy_2,
    {
        self.expected_fn.destroy();
        self.runner.destroy();
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: Ptr<function_2<Args0, ReturnType>>,
    ) where
        WasmRunnerBase: CreateSig<ReturnType, Args0>,
        __policy_func<unsafe fn(*const __policy_storage, Args0) -> ReturnType>: NewCopy_3,
    {
        self.runner.construct(test_execution_tier::TURBOFAN);
        self.m().expected_fn = function_2::<Args0, ReturnType>::new_copy(expected_fn);
        self.m().sig = WasmRunnerBase::canonicalize_sig(<WasmRunnerBase as CreateSig<ReturnType, Args0>>::create_sig(
            &self.runner,
        ));
        self.m().c_wasm_entry = Handle_2::<Code>::new();
        rt::scoped!(vector<u8, allocator<u8>>, code = vector::from_initializer_list(wasm_function_bytes));
        self.runner.build_str(code.data_mut(), code.data_mut().add(code.size()));
        self.m().wasm_code = self.runner.builder().get_function_code(0);
        self.m().c_wasm_entry = compile_c_wasm_entry(self.runner.isolate(), self.sig);
    }
}

pub type CWasmEntryArgTesterI32F64 = CWasmEntryArgTester<WasmRunner4<f64, i32, isize, f32>, function_11<i32>>;

impl CWasmEntryArgTesterI32F64 {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.expected_fn.destroy();
        self.runner.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, wasm_function_bytes: initializer_list<u8>, expected_fn: Ptr<function_11<i32>>) {
        self.runner.construct(test_execution_tier::TURBOFAN);
        self.m().expected_fn = <function_11<i32>>::new_copy(expected_fn);
        self.m().sig = WasmRunnerBase::canonicalize_sig(self.runner.create_sig_i32_f64());
        self.m().c_wasm_entry = Handle_2::<Code>::new();
        rt::scoped!(vector<u8, allocator<u8>>, code = vector::from_initializer_list(wasm_function_bytes));
        self.runner.build_str(code.data_mut(), code.data_mut().add(code.size()));
        self.m().wasm_code = self.runner.builder().get_function_code(0);
        self.m().c_wasm_entry = compile_c_wasm_entry(self.runner.isolate(), self.sig);
    }

    #[inline]
    pub unsafe fn write_to_buffer_isize(
        &self,
        packer: Ptr<CWasmArgumentsPacker>,
        first: i32,
        rest: isize,
        rest_2: f32,
        rest_3: f64,
    ) {
        packer.push(first);
        self.write_to_buffer_f32(packer, rest, rest_2, rest_3);
    }

    #[inline]
    pub unsafe fn write_to_buffer_f32(&self, packer: Ptr<CWasmArgumentsPacker>, first: isize, rest: f32, rest_2: f64) {
        packer.push(first);
        self.write_to_buffer_f64(packer, rest, rest_2);
    }

    #[inline]
    pub unsafe fn check_call(&self, args: i32, args_2: isize, args_3: f32, args_4: f64) {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(self.sig) as usize));
        self.write_to_buffer_isize(packer, args, args_2, args_3, args_4);
        let wasm_call_target = get_process_wide_wasm_code_pointer_table()
            .allocate_and_initialize_entry(self.wasm_code.instruction_start(), self.wasm_code.signature_hash());
        let object_ref = DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_instance_object(
            self.runner.builder().instance_object(),
        );
        Execution::call_wasm(
            self.runner.isolate(),
            DirectHandle::from_handle(self.c_wasm_entry),
            wasm_call_target,
            object_ref,
            packer.argv(),
        );
        get_process_wide_wasm_code_pointer_table().free_entry(wasm_call_target);
        check!(!self.runner.isolate().has_exception(), c"!runner_.isolate()->has_exception()");
        packer.reset();
        // Check the result.
        let result = packer.pop::<f64>();
        let expected = self.expected_fn.call(args, args_2, args_3, args_4);
        check_double_eq!(expected, result, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

pub type CWasmEntryArgTesterIsize = CWasmEntryArgTester<WasmRunner<f64, isize>, function_2<isize, f64>>;

pub type CWasmEntryArgTesterI32I32 = CWasmEntryArgTester<WasmRunner<i32, i32>, function_2<i32, i32>>;

pub type CWasmEntryArgTesterF64Isize = CWasmEntryArgTester<WasmRunner<isize, f64>, function_2<f64, isize>>;

impl<T: Copy, U: Copy> CWasmEntryArgTester<T, U> {
    #[inline]
    pub unsafe fn write_to_buffer_f64<First: Copy>(&self, packer: Ptr<CWasmArgumentsPacker>, first: First, rest: f64) {
        packer.push(first);
        self.write_to_buffer(packer, rest);
    }

    #[inline]
    pub unsafe fn write_to_buffer<V: Copy>(&self, packer: Ptr<CWasmArgumentsPacker>, first: V) { packer.push(first); }
}

impl<Args0: Copy> CWasmEntryArgTester<WasmRunner<f64, Args0>, function_2<Args0, f64>> {
    #[inline]
    pub unsafe fn check_call(&self, args: Args0) {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(self.sig) as usize));
        self.write_to_buffer(packer, args);
        let wasm_call_target = get_process_wide_wasm_code_pointer_table()
            .allocate_and_initialize_entry(self.wasm_code.instruction_start(), self.wasm_code.signature_hash());
        let object_ref = DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_instance_object(
            self.runner.builder().instance_object(),
        );
        Execution::call_wasm(
            self.runner.isolate(),
            DirectHandle::from_handle(self.c_wasm_entry),
            wasm_call_target,
            object_ref,
            packer.argv(),
        );
        get_process_wide_wasm_code_pointer_table().free_entry(wasm_call_target);
        check!(!self.runner.isolate().has_exception(), c"!runner_.isolate()->has_exception()");
        packer.reset();
        // Check the result.
        let result = packer.pop::<f64>();
        let expected = self.expected_fn.call_3(args);
        check_double_eq!(expected, result, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl CWasmEntryArgTesterI32I32 {
    #[inline]
    pub unsafe fn check_call(&self, args: i32) {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(self.sig) as usize));
        self.write_to_buffer(packer, args);
        let wasm_call_target = get_process_wide_wasm_code_pointer_table()
            .allocate_and_initialize_entry(self.wasm_code.instruction_start(), self.wasm_code.signature_hash());
        let object_ref = DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_instance_object(
            self.runner.builder().instance_object(),
        );
        Execution::call_wasm(
            self.runner.isolate(),
            DirectHandle::from_handle(self.c_wasm_entry),
            wasm_call_target,
            object_ref,
            packer.argv(),
        );
        get_process_wide_wasm_code_pointer_table().free_entry(wasm_call_target);
        check!(!self.runner.isolate().has_exception(), c"!runner_.isolate()->has_exception()");
        packer.reset();
        // Check the result.
        let result = packer.pop::<i32>();
        let expected = self.expected_fn.call_3(args);
        check_eq!(expected, result, c"expected == result");
    }
}

impl CWasmEntryArgTesterF64Isize {
    #[inline]
    pub unsafe fn check_call(&self, args: f64) {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size(self.sig) as usize));
        self.write_to_buffer(packer, args);
        let wasm_call_target = get_process_wide_wasm_code_pointer_table()
            .allocate_and_initialize_entry(self.wasm_code.instruction_start(), self.wasm_code.signature_hash());
        let object_ref = DirectHandle::<Object, Handle<Object>>::from_direct_handle_wasm_instance_object(
            self.runner.builder().instance_object(),
        );
        Execution::call_wasm(
            self.runner.isolate(),
            DirectHandle::from_handle(self.c_wasm_entry),
            wasm_call_target,
            object_ref,
            packer.argv(),
        );
        get_process_wide_wasm_code_pointer_table().free_entry(wasm_call_target);
        check!(!self.runner.isolate().has_exception(), c"!runner_.isolate()->has_exception()");
        packer.reset();
        // Check the result.
        let result = packer.pop::<isize>();
        let expected = self.expected_fn.call_3(args);
        check_eq!(expected, result, c"expected == result");
    }
}

impl rt::Destroy for CWasmEntryArgTesterF64F64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTesterF64F64) { CWasmEntryArgTesterF64F64::destroy(&*this) }
}

impl rt::Destroy for CWasmEntryArgTesterF32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTesterF32) { CWasmEntryArgTesterF32::destroy(&*this) }
}

impl rt::Destroy for CWasmEntryArgTesterI32F64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTesterI32F64) { CWasmEntryArgTesterI32F64::destroy(&*this) }
}

impl rt::Destroy for CWasmEntryArgTesterIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTesterIsize) { CWasmEntryArgTesterIsize::destroy(&*this) }
}

impl rt::Destroy for CWasmEntryArgTesterI32I32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTesterI32I32) { CWasmEntryArgTesterI32I32::destroy(&*this) }
}

impl rt::Destroy for CWasmEntryArgTesterF64Isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTesterF64Isize) { CWasmEntryArgTesterF64Isize::destroy(&*this) }
}

/// Pass int32_t, return int32_t.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingInt32Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CWasmEntryTestTestCWasmEntryArgPassingInt32Test, base: WasmExecutionTestBase);

impl CWasmEntryTestTestCWasmEntryArgPassingInt32Test {
    pub unsafe fn test_body(&self) {
        // Return 2*<0> + 1.
        rt::object!(
            tester = CWasmEntryArgTesterI32I32::construct(
                initializer_list::of(&[
                    EXPR_I32_CONST as u8,
                    2 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I32_MUL as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8
                ]),
                Ptr::to(
                    &mut rt::scoped::<function_2<i32, i32>>(rt::function!(|a: i32| add_with_wraparound(
                        mul_with_wraparound_i32(2, a),
                        1
                    )))
                    .0
                )
            )
        );
        let range = ValueHelper::int32_vector();
        for v in rt::values(range.begin(), range.end()) {
            tester.check_call(v);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CWasmEntryTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestCWasmEntryArgPassing_int32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 93)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 93), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 93), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingInt32Test>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingInt32Test>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_int32_test())).0).release().cast())
    };
}

impl CWasmEntryTestTestCWasmEntryArgPassingInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT32_TEST_VTABLE));
        // Pass int32_t, return int32_t.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingInt32TestVtable {
    pub destroy: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt32Test),
    pub delete: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt32Test),
    pub set_up: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt32Test),
    pub tear_down: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt32Test),
    pub test_body: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt32Test),
    pub setup: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTestTestCWasmEntryArgPassingInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingInt32TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Pass int64_t, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test, base: WasmExecutionTestBase);

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test {
    pub unsafe fn test_body(&self) {
        // Return (double)<0>.
        rt::object!(
            tester = CWasmEntryArgTesterIsize::construct(
                initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_F64_S_CONVERT_I64 as u8]),
                Ptr::to(&mut rt::scoped::<function_2<isize, f64>>(rt::function!(|a: isize| a as f64)).0)
            )
        );
        let range = ValueHelper::int64_vector();
        for v in rt::values(range.begin(), range.end()) {
            tester.check_call(v);
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_double_int64_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CWasmEntryTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestCWasmEntryArgPassing_double_int64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 105)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 105), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 105), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_double_int64_test())).0).release().cast())
    };
}

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_INT64_TEST_VTABLE));
        // Pass int64_t, return double.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestVtable {
    pub destroy: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test),
    pub delete: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test),
    pub set_up: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test),
    pub tear_down: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test),
    pub test_body: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test),
    pub setup:
        unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Pass double, return int64_t.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest, base: WasmExecutionTestBase);

impl CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest {
    pub unsafe fn test_body(&self) {
        // Return (int64_t)<0>.
        rt::object!(
            tester = CWasmEntryArgTesterF64Isize::construct(
                initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_I64_S_CONVERT_F64 as u8]),
                Ptr::to(&mut rt::scoped::<function_2<f64, isize>>(rt::function!(|d: f64| rt::f64_to_isize(d))).0)
            )
        );
        let range = ValueHelper::float64_vector();
        for d in rt::values(range.begin(), range.end()) {
            if is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<isize, f64>,
                _,
                DstRangeRelationToSrcRangeImpl<isize, f64>,
            >(d)
            {
                tester.check_call(d);
            }
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT64_DOUBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_int64_double_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT64_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CWasmEntryTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestCWasmEntryArgPassing_int64_double".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 115), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_int64_double_test())).0).release().cast())
    };
}

impl CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT64_DOUBLE_TEST_VTABLE));
        // Pass double, return int64_t.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestVtable {
    pub destroy: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest),
    pub delete: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest),
    pub set_up: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest),
    pub tear_down: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest),
    pub test_body: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest),
    pub setup:
        unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT64_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Pass float, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest, base: WasmExecutionTestBase);

impl CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest {
    pub unsafe fn test_body(&self) {
        // Return 2*(double)<0> + 1.
        rt::object!(
            tester = CWasmEntryArgTesterF32::construct(
                initializer_list::of(&[
                    EXPR_F64_CONST as u8,
                    bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 8) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 16) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 24) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 32) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 40) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 48) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 2.0)) >> 56) as u8,
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_F64_CONVERT_F32 as u8,
                    EXPR_F64_MUL as u8,
                    EXPR_F64_CONST as u8,
                    bit_cast::<usize, f64>(Ptr::to(&mut 1.0)) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 1.0)) >> 8) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 1.0)) >> 16) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 1.0)) >> 24) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 1.0)) >> 32) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 1.0)) >> 40) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 1.0)) >> 48) as u8,
                    (bit_cast::<usize, f64>(Ptr::to(&mut 1.0)) >> 56) as u8,
                    EXPR_F64_ADD as u8,
                ]),
                Ptr::to(&mut rt::scoped::<function_2<f32, f64>>(rt::function!(|f: f32| 2.0 * f as f64 + 1.0)).0)
            )
        );
        let range = ValueHelper::float32_vector();
        for f in rt::values(range.begin(), range.end()) {
            tester.check_call(f);
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_FLOAT_DOUBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_float_double_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_FLOAT_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CWasmEntryTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestCWasmEntryArgPassing_float_double".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 129), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_float_double_test())).0).release().cast())
    };
}

impl CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_FLOAT_DOUBLE_TEST_VTABLE));
        // Pass float, return double.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestVtable {
    pub destroy: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest),
    pub delete: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest),
    pub set_up: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest),
    pub tear_down: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest),
    pub test_body: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest),
    pub setup:
        unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_FLOAT_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Pass two doubles, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest, base: WasmExecutionTestBase);

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest {
    pub unsafe fn test_body(&self) {
        // Return <0> + <1>.
        rt::object!(
            tester = CWasmEntryArgTesterF64F64::construct(
                initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_F64_ADD as u8]),
                Ptr::to(&mut rt::scoped::<function_4<f64, f64, f64>>(rt::function!(|a: f64, b: f64| a + b)).0)
            )
        );
        let range = ValueHelper::float64_vector();
        for d1 in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::float64_vector();
            for d2 in rt::values(range_2.begin(), range_2.end()) {
                tester.check_call(d1, d2);
            }
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_DOUBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_double_double_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CWasmEntryTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestCWasmEntryArgPassing_double_double".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 141), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_double_double_test())).0).release().cast())
    };
}

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_DOUBLE_TEST_VTABLE));
        // Pass two doubles, return double.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestVtable {
    pub destroy: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest),
    pub delete: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest),
    pub set_up: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest),
    pub tear_down: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest),
    pub test_body: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest),
    pub setup:
        unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// Pass int32_t, int64_t, float and double, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest, base: WasmExecutionTestBase);

impl CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest {
    pub unsafe fn test_body(&self) {
        // Convert all arguments to double, add them and return the sum.
        // <0+1+2> + <3>
        // <0+1> + <2>
        // <0> + <1>
        rt::object!(
            tester = CWasmEntryArgTesterI32F64::construct(
                initializer_list::of(&[
                    EXPR_LOCAL_GET as u8,
                    0,
                    /* <0> to double */ EXPR_F64_S_CONVERT_I32 as u8,
                    EXPR_LOCAL_GET as u8,
                    1,
                    EXPR_F64_S_CONVERT_I64 as u8,
                    /* <1> to double */ EXPR_F64_ADD as u8,
                    EXPR_LOCAL_GET as u8,
                    2,
                    EXPR_F64_CONVERT_F32 as u8,
                    /* <2> to double */ EXPR_F64_ADD as u8,
                    EXPR_LOCAL_GET as u8,
                    3,
                    /* <3> */ EXPR_F64_ADD as u8
                ]),
                Ptr::to(
                    &mut rt::scoped::<function_11<i32>>(rt::function!(|a: i32, b: isize, c: f32, d: f64| 0.0
                        + a as f64
                        + b as f64
                        + c as f64
                        + d))
                    .0
                )
            )
        );
        let test_values_i32 = ValueHelper::int32_vector();
        let test_values_i64 = ValueHelper::int64_vector();
        let test_values_f32 = ValueHelper::float32_vector();
        let test_values_f64 = ValueHelper::float64_vector();
        let max_len =
            test_values_i32.size().max(test_values_i64.size()).max(test_values_f32.size().max(test_values_f64.size()));
        for i in 0..max_len {
            let i32_ = *test_values_i32.index(rt::rem(i, test_values_i32.size()));
            let i64_ = *test_values_i64.index(rt::rem(i, test_values_i64.size()));
            let f32_ = *test_values_f32.index(rt::rem(i, test_values_f32.size()));
            let f64_ = *test_values_f64.index(rt::rem(i, test_values_f64.size()));
            tester.check_call(i32_, i64_, f32_, f64_);
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_ALL_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_all_types_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_ALL_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CWasmEntryTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestCWasmEntryArgPassing_AllTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 153)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 153), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".p(), 153), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingAllTypesTest>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_all_types_test())).0).release().cast())
    };
}

impl CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_ALL_TYPES_TEST_VTABLE));
        // Pass int32_t, int64_t, float and double, return double.
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestVtable {
    pub destroy: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest),
    pub delete: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest),
    pub set_up: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest),
    pub tear_down: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest),
    pub test_body: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest),
    pub setup: unsafe fn(*mut CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_ALL_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
