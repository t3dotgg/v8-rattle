// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/c-wasm-entry-unittest.cc

use crate::include::v8_maybe;
use crate::lib::algorithm::CallWithContext;
use crate::lib::functional::{NewCopy_3, __policy_func, __policy_storage, function_11, function_3, function_4};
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
use crate::lib::type_traits::{CallWithSeed, CallWithSmiValue};
use crate::lib::vector::vector;
use crate::src::base::logging::{CmpEqImpl, check, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImpl;
use crate::src::compiler::wasm_compiler::compile_c_wasm_entry;
use crate::src::copies::base::overflowing_math::{add_with_wraparound_i32, mul_with_wraparound_i32};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_opcodes::{
    EXPR_F64_ADD, EXPR_F64_CONST, EXPR_F64_CONVERT_F32, EXPR_F64_MUL, EXPR_F64_S_CONVERT_I32, EXPR_F64_S_CONVERT_I64,
    EXPR_I32_ADD, EXPR_I32_CONST, EXPR_I32_MUL, EXPR_I64_S_CONVERT_F64, EXPR_LOCAL_GET,
};
use crate::test_::common::value_helper::{ValueHelper, check_double_eq};
use crate::test_::common::wasm::wasm_run_utils::{CreateSig, TestingModuleBuilder, WasmRunnerBase, test_execution_tier};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner2, WasmRunner4};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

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
    pub sig: *const CanonicalSig,
    pub c_wasm_entry: Handle<Code>,
    pub wasm_code: *mut WasmCode,
}

pub type CWasmEntryArgTesterF64F64 = CWasmEntryArgTester<WasmRunner2<f64, f64, f64>, function_4<f64, f64, f64>>;

impl<T: Copy, U: Copy> CWasmEntryArgTester<T, U> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        U: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        T: Destroy,
    {
        <U as v8_maybe::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).expected_fn);
        <T as Destroy>::destroy(&raw mut (*this).runner);
    }

    #[inline]
    pub unsafe fn write_to_buffer_f64<First: Copy>(
        this: *mut Self,
        packer: *mut CWasmArgumentsPacker,
        first: First,
        rest: f64,
    ) {
        CWasmArgumentsPacker::push::<First>(packer, first);
        Self::write_to_buffer::<f64>(this, packer, rest);
    }

    #[inline]
    pub unsafe fn write_to_buffer<V: Copy>(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: V) {
        CWasmArgumentsPacker::push::<V>(packer, first);
    }
}

pub type CWasmEntryArgTesterF32 = CWasmEntryArgTester<WasmRunner<f64, f32>, function_3<f32, f64>>;

pub type CWasmEntryArgTesterI32F64 = CWasmEntryArgTester<WasmRunner4<f64, i32, isize, f32>, function_11<i32>>;

pub type CWasmEntryArgTesterIsize = CWasmEntryArgTester<WasmRunner<f64, isize>, function_3<isize, f64>>;

pub type CWasmEntryArgTesterI32I32 = CWasmEntryArgTester<WasmRunner<i32, i32>, function_3<i32, i32>>;

pub type CWasmEntryArgTesterF64Isize = CWasmEntryArgTester<WasmRunner<isize, f64>, function_3<f64, isize>>;

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl CWasmEntryArgTesterF64F64 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut function_4<f64, f64, f64>,
    ) {
        WasmRunner2::<f64, f64, f64>::construct(&raw mut (*this).runner, test_execution_tier::TURBOFAN);
        (*this).expected_fn = function_4::<f64, f64, f64>::new_copy(expected_fn);
        (*this).sig =
            WasmRunnerBase::canonicalize_sig(WasmRunnerBase::create_sig_f64_f64(&raw mut (*this).runner.base.base));
        (*this).c_wasm_entry = Handle::<Code>::new();
        rt::scoped!(vector<u8, allocator<u8>>, code = vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(wasm_function_bytes));
        WasmRunnerBase::build_str(
            &raw mut (*this).runner.base.base,
            vector::<u8, allocator<u8>>::data_mut(&raw mut code),
            vector::<u8, allocator<u8>>::data_mut(&raw mut code)
                .add(vector::<u8, allocator<u8>>::size(&raw const code)),
        );
        (*this).wasm_code =
            TestingModuleBuilder::get_function_code(WasmRunnerBase::builder(&raw mut (*this).runner.base.base), 0);
        (*this).c_wasm_entry =
            compile_c_wasm_entry(WasmRunnerBase::isolate(&raw const (*this).runner.base.base), (*this).sig);
    }

    #[inline]
    pub unsafe fn check_call(this: *mut Self, args: f64, args_2: f64) {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size((*this).sig) as usize));
        Self::write_to_buffer_f64::<f64>(this, packer, args, args_2);
        let wasm_call_target = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            WasmCode::instruction_start((*this).wasm_code),
            WasmCode::signature_hash((*this).wasm_code),
        );
        let object_ref = DirectHandle::<Object>::from_direct_handle_wasm_instance_object(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner.base.base)),
        );
        Execution::call_wasm(
            WasmRunnerBase::isolate(&raw const (*this).runner.base.base),
            DirectHandle::<Code>::from_handle((*this).c_wasm_entry),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), wasm_call_target);
        check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner.base.base)),
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::pop::<f64>(packer);
        let expected = function_4::<f64, f64, f64>::call_2(&raw const (*this).expected_fn, args, args_2);
        check_double_eq!(expected, result, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl<ReturnType: Copy, Args0: Copy> CWasmEntryArgTester<WasmRunner<ReturnType, Args0>, function_3<Args0, ReturnType>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut function_3<Args0, ReturnType>,
    ) where
        WasmRunnerBase: CreateSig<ReturnType, Args0>,
        __policy_func<unsafe fn(*const __policy_storage, Args0) -> ReturnType>: NewCopy_3,
    {
        WasmRunner::<ReturnType, Args0>::construct(&raw mut (*this).runner, test_execution_tier::TURBOFAN);
        (*this).expected_fn = function_3::<Args0, ReturnType>::new_copy(expected_fn);
        (*this).sig = WasmRunnerBase::canonicalize_sig(<WasmRunnerBase as CreateSig<ReturnType, Args0>>::create_sig(
            &raw mut (*this).runner.base.base,
        ));
        (*this).c_wasm_entry = Handle::<Code>::new();
        rt::scoped!(vector<u8, allocator<u8>>, code = vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(wasm_function_bytes));
        WasmRunnerBase::build_str(
            &raw mut (*this).runner.base.base,
            vector::<u8, allocator<u8>>::data_mut(&raw mut code),
            vector::<u8, allocator<u8>>::data_mut(&raw mut code)
                .add(vector::<u8, allocator<u8>>::size(&raw const code)),
        );
        (*this).wasm_code =
            TestingModuleBuilder::get_function_code(WasmRunnerBase::builder(&raw mut (*this).runner.base.base), 0);
        (*this).c_wasm_entry =
            compile_c_wasm_entry(WasmRunnerBase::isolate(&raw const (*this).runner.base.base), (*this).sig);
    }

    #[inline]
    pub unsafe fn check_call_2(this: *mut Self, args: Args0)
    where
        ReturnType: CmpEqImpl<ReturnType>,
    {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size((*this).sig) as usize));
        Self::write_to_buffer::<Args0>(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            WasmCode::instruction_start((*this).wasm_code),
            WasmCode::signature_hash((*this).wasm_code),
        );
        let object_ref = DirectHandle::<Object>::from_direct_handle_wasm_instance_object(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner.base.base)),
        );
        Execution::call_wasm(
            WasmRunnerBase::isolate(&raw const (*this).runner.base.base),
            DirectHandle::<Code>::from_handle((*this).c_wasm_entry),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), wasm_call_target);
        check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner.base.base)),
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::pop::<ReturnType>(packer);
        let expected = function_3::<Args0, ReturnType>::call(&raw const (*this).expected_fn, args);
        let _cmp = <ReturnType as CmpEqImpl<ReturnType>>::cmp_eq_impl(expected, result);
        rt::check!(_cmp, v8_fatal, c"expected == result");
    }
}

impl CWasmEntryArgTesterI32F64 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut function_11<i32>,
    ) {
        WasmRunner4::<f64, i32, isize, f32>::construct(&raw mut (*this).runner, test_execution_tier::TURBOFAN);
        (*this).expected_fn = <function_11<i32>>::new_copy(expected_fn);
        (*this).sig =
            WasmRunnerBase::canonicalize_sig(WasmRunnerBase::create_sig_i32_f64(&raw mut (*this).runner.base.base));
        (*this).c_wasm_entry = Handle::<Code>::new();
        rt::scoped!(vector<u8, allocator<u8>>, code = vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(wasm_function_bytes));
        WasmRunnerBase::build_str(
            &raw mut (*this).runner.base.base,
            vector::<u8, allocator<u8>>::data_mut(&raw mut code),
            vector::<u8, allocator<u8>>::data_mut(&raw mut code)
                .add(vector::<u8, allocator<u8>>::size(&raw const code)),
        );
        (*this).wasm_code =
            TestingModuleBuilder::get_function_code(WasmRunnerBase::builder(&raw mut (*this).runner.base.base), 0);
        (*this).c_wasm_entry =
            compile_c_wasm_entry(WasmRunnerBase::isolate(&raw const (*this).runner.base.base), (*this).sig);
    }

    #[inline]
    pub unsafe fn write_to_buffer_isize(
        this: *mut Self,
        packer: *mut CWasmArgumentsPacker,
        first: i32,
        rest: isize,
        rest_2: f32,
        rest_3: f64,
    ) {
        CWasmArgumentsPacker::push::<i32>(packer, first);
        Self::write_to_buffer_f32(this, packer, rest, rest_2, rest_3);
    }

    #[inline]
    pub unsafe fn write_to_buffer_f32(
        this: *mut Self,
        packer: *mut CWasmArgumentsPacker,
        first: isize,
        rest: f32,
        rest_2: f64,
    ) {
        CWasmArgumentsPacker::push::<isize>(packer, first);
        Self::write_to_buffer_f64::<f32>(this, packer, rest, rest_2);
    }

    #[inline]
    pub unsafe fn check_call(this: *mut Self, args: i32, args_2: isize, args_3: f32, args_4: f64) {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size((*this).sig) as usize));
        Self::write_to_buffer_isize(this, packer, args, args_2, args_3, args_4);
        let wasm_call_target = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            WasmCode::instruction_start((*this).wasm_code),
            WasmCode::signature_hash((*this).wasm_code),
        );
        let object_ref = DirectHandle::<Object>::from_direct_handle_wasm_instance_object(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner.base.base)),
        );
        Execution::call_wasm(
            WasmRunnerBase::isolate(&raw const (*this).runner.base.base),
            DirectHandle::<Code>::from_handle((*this).c_wasm_entry),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), wasm_call_target);
        check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner.base.base)),
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::pop::<f64>(packer);
        let expected = <function_11<i32>>::call(&raw const (*this).expected_fn, args, args_2, args_3, args_4);
        check_double_eq!(expected, result, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl<Args0: Copy> CWasmEntryArgTester<WasmRunner<f64, Args0>, function_3<Args0, f64>> {
    #[inline]
    pub unsafe fn check_call(this: *mut Self, args: Args0) {
        rt::object!(packer = CWasmArgumentsPacker::construct(CWasmArgumentsPacker::total_size((*this).sig) as usize));
        Self::write_to_buffer::<Args0>(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            WasmCode::instruction_start((*this).wasm_code),
            WasmCode::signature_hash((*this).wasm_code),
        );
        let object_ref = DirectHandle::<Object>::from_direct_handle_wasm_instance_object(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner.base.base)),
        );
        Execution::call_wasm(
            WasmRunnerBase::isolate(&raw const (*this).runner.base.base),
            DirectHandle::<Code>::from_handle((*this).c_wasm_entry),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), wasm_call_target);
        check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner.base.base)),
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::pop::<f64>(packer);
        let expected = function_3::<Args0, f64>::call(&raw const (*this).expected_fn, args);
        check_double_eq!(expected, result, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl<T: Copy, U: Copy> rt::Destroy for CWasmEntryArgTester<T, U>
where
    U: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester<T, U>) { CWasmEntryArgTester::<T, U>::destroy(this) }
}

/// Pass int32_t, return int32_t.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingInt32Test {
    pub base: WasmExecutionTestBase,
}

impl CWasmEntryTestTestCWasmEntryArgPassingInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Return 2*<0> + 1.
        rt::local!(tester, CWasmEntryArgTesterI32I32);
        {
            rt::temp!(t, function_3<i32, i32>);
            CWasmEntryArgTesterI32I32::construct(
                tester,
                initializer_list::of(&[
                    EXPR_I32_CONST as u8,
                    2 & (1u8 << 7).wrapping_sub(1),
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_I32_MUL as u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                ]),
                {
                    function_3::<i32, i32>::construct_2::<CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure>(
                        t.p(),
                        CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure { _empty: 0 },
                    );
                    t.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range = ValueHelper::int32_vector();
        for v in rt::values(range.begin(), range.end()) {
            CWasmEntryArgTesterI32I32::check_call_2(tester, v);
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestCWasmEntryArgPassing_int32".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 93)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 93), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 93), UniquePtrCWasmEntryTestTestCWasmEntryArgPassingInt32Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CWasmEntryTestTestCWasmEntryArgPassingInt32Test>, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingInt32Test>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingInt32Test>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_int32_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure {
    pub _empty: u8,
}

impl CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32) -> i32 { add_with_wraparound_i32(mul_with_wraparound_i32(2, a), 1) }
}

impl CWasmEntryTestTestCWasmEntryArgPassingInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT32_TEST_VTABLE);
        // Pass int32_t, return int32_t.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingInt32TestVtable {
        destroy: CWasmEntryTestTestCWasmEntryArgPassingInt32Test::destroy,
        delete: |p0| unsafe {
            CWasmEntryTestTestCWasmEntryArgPassingInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CWasmEntryTestTestCWasmEntryArgPassingInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(CWasmEntryTestTestCWasmEntryArgPassingInt32TestTestBodyClosure as CallWithSeed<i32, i32, 0, 0>: call(this: *const Self, a: i32) -> i32 = Self::call);

/// Pass int64_t, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test {
    pub base: WasmExecutionTestBase,
}

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Return (double)<0>.
        rt::local!(tester, CWasmEntryArgTesterIsize);
        {
            rt::temp!(t, function_3<isize, f64>);
            CWasmEntryArgTesterIsize::construct(
                tester,
                initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_F64_S_CONVERT_I64 as u8]),
                {
                    function_3::<isize, f64>::construct_2::<
                        CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure,
                    >(
                        t.p(), CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure { _empty: 0 }
                    );
                    t.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range = ValueHelper::int64_vector();
        for v in rt::values(range.begin(), range.end()) {
            CWasmEntryArgTesterIsize::check_call(tester, v);
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_double_int64_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_INT64_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestCWasmEntryArgPassing_double_int64".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 105)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 105), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 105), UniquePtrCWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test>, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_double_int64_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure {
    pub _empty: u8,
}

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: isize) -> f64 { a as f64 }
}

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_INT64_TEST_VTABLE);
        // Pass int64_t, return double.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestVtable {
        destroy: CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test::destroy,
        delete: |p0| unsafe {
            CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(CWasmEntryTestTestCWasmEntryArgPassingDoubleInt64TestTestBodyClosure as CallWithSeed<isize, f64, 0, 0>: call(this: *const Self, a: isize) -> f64 = Self::call);

/// Pass double, return int64_t.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest {
    pub base: WasmExecutionTestBase,
}

impl CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Return (int64_t)<0>.
        rt::local!(tester, CWasmEntryArgTesterF64Isize);
        {
            rt::temp!(t, function_3<f64, isize>);
            CWasmEntryArgTesterF64Isize::construct(
                tester,
                initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_I64_S_CONVERT_F64 as u8]),
                {
                    function_3::<f64, isize>::construct_2::<
                        CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure,
                    >(
                        t.p(), CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure { _empty: 0 }
                    );
                    t.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range = ValueHelper::float64_vector();
        for d in rt::values(range.begin(), range.end()) {
            if is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<isize, f64>,
                0,
                DstRangeRelationToSrcRangeImpl<isize, f64>,
            >(d)
            {
                CWasmEntryArgTesterF64Isize::check_call_2(tester, d);
            }
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT64_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_int64_double_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT64_DOUBLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestCWasmEntryArgPassing_int64_double".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 115)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 115), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 115), UniquePtrCWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest>, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_int64_double_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure {
    pub _empty: u8,
}

impl CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, d: f64) -> isize { rt::f64_to_isize(d) }
}

impl CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_INT64_DOUBLE_TEST_VTABLE);
        // Pass double, return int64_t.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestVtable {
        destroy: CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest::destroy,
        delete: |p0| unsafe {
            CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(CWasmEntryTestTestCWasmEntryArgPassingInt64DoubleTestTestBodyClosure as CallWithSeed<f64, isize, 0, 0>: call(this: *const Self, d: f64) -> isize = Self::call);

/// Pass float, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest {
    pub base: WasmExecutionTestBase,
}

impl CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Return 2*(double)<0> + 1.
        rt::local!(tester, CWasmEntryArgTesterF32);
        {
            rt::temp!(t, function_3<f32, f64>);
            CWasmEntryArgTesterF32::construct(
                tester,
                initializer_list::of(&[
                    EXPR_F64_CONST as u8,
                    bit_cast::<f64, usize>(&2.0) as u8,
                    (bit_cast::<f64, usize>(&2.0) >> 8) as u8,
                    (bit_cast::<f64, usize>(&2.0) >> 16) as u8,
                    (bit_cast::<f64, usize>(&2.0) >> 24) as u8,
                    (bit_cast::<f64, usize>(&2.0) >> 32) as u8,
                    (bit_cast::<f64, usize>(&2.0) >> 40) as u8,
                    (bit_cast::<f64, usize>(&2.0) >> 48) as u8,
                    (bit_cast::<f64, usize>(&2.0) >> 56) as u8,
                    EXPR_LOCAL_GET as u8,
                    0,
                    EXPR_F64_CONVERT_F32 as u8,
                    EXPR_F64_MUL as u8,
                    EXPR_F64_CONST as u8,
                    bit_cast::<f64, usize>(&1.0) as u8,
                    (bit_cast::<f64, usize>(&1.0) >> 8) as u8,
                    (bit_cast::<f64, usize>(&1.0) >> 16) as u8,
                    (bit_cast::<f64, usize>(&1.0) >> 24) as u8,
                    (bit_cast::<f64, usize>(&1.0) >> 32) as u8,
                    (bit_cast::<f64, usize>(&1.0) >> 40) as u8,
                    (bit_cast::<f64, usize>(&1.0) >> 48) as u8,
                    (bit_cast::<f64, usize>(&1.0) >> 56) as u8,
                    EXPR_F64_ADD as u8,
                ]),
                {
                    function_3::<f32, f64>::construct_2::<
                        CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure,
                    >(
                        t.p(), CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure { _empty: 0 }
                    );
                    t.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range = ValueHelper::float32_vector();
        for f in rt::values(range.begin(), range.end()) {
            CWasmEntryArgTesterF32::check_call(tester, f);
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_FLOAT_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_float_double_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_FLOAT_DOUBLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestCWasmEntryArgPassing_float_double".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 129)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 129), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 129), UniquePtrCWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest>, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_float_double_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure {
    pub _empty: u8,
}

impl CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, f: f32) -> f64 { 2.0 * f as f64 + 1.0 }
}

impl CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_FLOAT_DOUBLE_TEST_VTABLE);
        // Pass float, return double.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestVtable {
        destroy: CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest::destroy,
        delete: |p0| unsafe {
            CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(CWasmEntryTestTestCWasmEntryArgPassingFloatDoubleTestTestBodyClosure as CallWithSeed<f32, f64, 0, 0>: call(this: *const Self, f: f32) -> f64 = Self::call);

/// Pass two doubles, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest {
    pub base: WasmExecutionTestBase,
}

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Return <0> + <1>.
        rt::local!(tester, CWasmEntryArgTesterF64F64);
        {
            rt::temp!(t, function_4<f64, f64, f64>);
            CWasmEntryArgTesterF64F64::construct(
                tester,
                initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_F64_ADD as u8]),
                {
                    function_4::<f64, f64, f64>::construct::<
                        CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure,
                    >(
                        t.p(), CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure { _empty: 0 }
                    );
                    t.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range = ValueHelper::float64_vector();
        for d1 in rt::values(range.begin(), range.end()) {
            let range_2 = ValueHelper::float64_vector();
            for d2 in rt::values(range_2.begin(), range_2.end()) {
                CWasmEntryArgTesterF64F64::check_call(tester, d1, d2);
            }
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_double_double_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_DOUBLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestCWasmEntryArgPassing_double_double".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 141)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 141), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 141), UniquePtrCWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest>, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_double_double_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure {
    pub _empty: u8,
}

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a + b }
}

impl CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_DOUBLE_DOUBLE_TEST_VTABLE);
        // Pass two doubles, return double.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestVtable {
        destroy: CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest::destroy,
        delete: |p0| unsafe {
            CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(CWasmEntryTestTestCWasmEntryArgPassingDoubleDoubleTestTestBodyClosure as CallWithContext<f64, f64, f64>: call(this: *const Self, a: f64, b: f64) -> f64 = Self::call);

/// Pass int32_t, int64_t, float and double, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest {
    pub base: WasmExecutionTestBase,
}

impl CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Convert all arguments to double, add them and return the sum.
        // <0+1+2> + <3>
        // <0+1> + <2>
        // <0> + <1>
        rt::local!(tester, CWasmEntryArgTesterI32F64);
        {
            rt::temp!(t, function_11<i32>);
            CWasmEntryArgTesterI32F64::construct(
                tester,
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
                    /* <3> */ EXPR_F64_ADD as u8,
                ]),
                {
                    <function_11<i32>>::construct::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure>(
                        t.p(),
                        CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure { _empty: 0 },
                    );
                    t.live()
                },
            );
        }
        let _tester = rt::guard(tester);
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
            CWasmEntryArgTesterI32F64::check_call(tester, i32_, i64_, f32_, f64_);
        }
    }
}

pub static C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_ALL_TYPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_c_wasm_entry_test_test_c_wasm_entry_arg_passing_all_types_test_test_info() {
    *C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_ALL_TYPES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TestCWasmEntryArgPassing_AllTypes".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 153)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 153), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(), 153), UniquePtrCWasmEntryTestTestCWasmEntryArgPassingAllTypesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest>, UniquePtrCWasmEntryTestTestCWasmEntryArgPassingAllTypesTest>(TestFactoryImpl::<CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest>::new_c_wasm_entry_test_test_c_wasm_entry_arg_passing_all_types_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure {
    pub _empty: u8,
}

impl CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: isize, c: f32, d: f64) -> f64 {
        0.0 + a as f64 + b as f64 + c as f64 + d
    }
}

impl CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(C_WASM_ENTRY_TEST_TEST_C_WASM_ENTRY_ARG_PASSING_ALL_TYPES_TEST_VTABLE);
        // Pass int32_t, int64_t, float and double, return double.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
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
    type_info: std::ptr::null(),
    slots: CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestVtable {
        destroy: CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest::destroy,
        delete: |p0| unsafe {
            CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CWasmEntryTestTestCWasmEntryArgPassingAllTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(CWasmEntryTestTestCWasmEntryArgPassingAllTypesTestTestBodyClosure as CallWithSmiValue<i32, isize, f32, f64, f64, 0>: call(this: *const Self, a: i32, b: isize, c: f32, d: f64) -> f64 = Self::call);
