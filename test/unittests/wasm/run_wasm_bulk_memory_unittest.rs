// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-bulk-memory-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test,
    UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test, allocator, make_unique,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, check_eq_4, check_le, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{array_vector, vector_of_2};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, handle};
use crate::src::objects::casting::cast;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged;
use crate::src::wasm::value_type::WASM_FUNC_REF;
use crate::src::wasm::wasm_constants::WASM_PAGE_SIZE;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_objects::WasmTableObject;
use crate::src::wasm::wasm_opcodes::{
    EXPR_CALL_INDIRECT, EXPR_DATA_DROP, EXPR_I32_CONST, EXPR_LOCAL_GET, EXPR_MEMORY_COPY, EXPR_MEMORY_FILL,
    EXPR_MEMORY_INIT, EXPR_TABLE_COPY, NUMERIC_PREFIX,
};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::to_byte_module_type_index;
use crate::test_::common::wasm::wasm_run_utils::{TestExecutionTier, TestingModuleBuilder, test_execution_tier};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner0, WasmRunner3};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn check_memory_equals(
    builder: Ptr<TestingModuleBuilder>,
    index: usize,
    expected: Ptr<vector<u8, allocator<u8>>>,
) {
    let mem_start = builder.raw_mem_start_u8();
    let mem_end = builder.raw_mem_end();
    let mem_size = rt::ptr_diff(mem_end, mem_start) as usize;
    check_le!(index, mem_size, c"index <= mem_size");
    check_le!(index.wrapping_add(expected.size()), mem_size, c"index + expected.size() <= mem_size");
    for i in 0..expected.size() {
        check_eq!(*expected.index(i), *mem_start.add(index.wrapping_add(i)), c"expected[i] == mem_start[index + i]");
    }
}

pub unsafe fn check_memory_equals_zero(builder: Ptr<TestingModuleBuilder>, index: usize, length: usize) {
    let mem_start = builder.raw_mem_start_u8();
    let mem_end = builder.raw_mem_end();
    let mem_size = rt::ptr_diff(mem_end, mem_start) as usize;
    check_le!(index, mem_size, c"index <= mem_size");
    check_le!(index.wrapping_add(length), mem_size, c"index + length <= mem_size");
    for i in 0..length {
        let _cmp = cmp_eq_impl_i32(0, *mem_start.add(index.wrapping_add(i)));
        rt::check!(_cmp, v8_fatal, c"0 == mem_start[index + i]");
    }
}

pub unsafe fn check_memory_equals_followed_by_zeroes(
    builder: Ptr<TestingModuleBuilder>,
    expected: Ptr<vector<u8, allocator<u8>>>,
) {
    check_memory_equals(builder, 0, expected);
    check_memory_equals_zero(builder, expected.size(), (builder.mem_size() as usize).wrapping_sub(expected.size()));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_init(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryInit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 51)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 51), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 51), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_init_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_init(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_init_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryInit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 51)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 51), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 51), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_init_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_init(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().add_passive_data_segment(array_vector::<_, 10>(RUN_WASM_MEMORY_INIT_DATA.p()));
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_INIT as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    // All zeroes.
    check_memory_equals_zero(r.builder(), 0, WASM_PAGE_SIZE);
    // Copy all bytes from data segment 0, to memory at [10, 20).
    check_eq_4!(0, r.call(10, 0, 10), c"0 == r.Call(10, 0, 10)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
            ])))
            .0,
        ),
    );
    // Copy bytes in range [5, 10) from data segment 0, to memory at [0, 5).
    check_eq_4!(0, r.call(0, 5, 5), c"0 == r.Call(0, 5, 5)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                5, 6, 7, 8, 9, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
            ])))
            .0,
        ),
    );
    // Copy 0 bytes does nothing.
    check_eq_4!(0, r.call(10, 1, 0), c"0 == r.Call(10, 1, 0)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                5, 6, 7, 8, 9, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
            ])))
            .0,
        ),
    );
    // Copy 0 at end of memory region or data segment is OK.
    check_eq_4!(0, r.call(WASM_PAGE_SIZE as u32, 0, 0), c"0 == r.Call(kWasmPageSize, 0, 0)");
    check_eq_4!(0, r.call(0, rt::len(RUN_WASM_MEMORY_INIT_DATA.p()) as u32, 0), c"0 == r.Call(0, sizeof(data), 0)");
}

pub static RUN_WASM_MEMORY_INIT_DATA: rt::Const<[u8; 10]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest),
    pub setup: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest),
    pub setup: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_init_out_of_bounds_data(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_init_out_of_bounds_data_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryInitOutOfBoundsData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 86)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 86), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 86), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_init_out_of_bounds_data_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_init_out_of_bounds_data(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_init_out_of_bounds_data_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryInitOutOfBoundsData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 86)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 86), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 86), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_init_out_of_bounds_data_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_init_out_of_bounds_data(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().add_passive_data_segment(array_vector::<_, 10>(RUN_WASM_MEMORY_INIT_OUT_OF_BOUNDS_DATA_DATA.p()));
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_INIT as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    let last_5_bytes = (WASM_PAGE_SIZE - 5) as u32;
    // Failing memory.init should not have any effect.
    check_eq!(0xDEADBEEF, r.call((WASM_PAGE_SIZE - 5) as u32, 0, 6), c"0xDEADBEEF == r.Call(kWasmPageSize - 5, 0, 6)");
    check_memory_equals(
        r.builder(),
        last_5_bytes as usize,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[0, 0, 0, 0, 0]))).0),
    );
    r.builder().blank_memory();
    check_eq!(0xDEADBEEF, r.call(0, 5, 6), c"0xDEADBEEF == r.Call(0, 5, 6)");
    check_memory_equals(
        r.builder(),
        last_5_bytes as usize,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[0, 0, 0, 0, 0]))).0),
    );
}

pub static RUN_WASM_MEMORY_INIT_OUT_OF_BOUNDS_DATA_DATA: rt::Const<[u8; 10]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_OUT_OF_BOUNDS_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_OUT_OF_BOUNDS_DATA_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_OUT_OF_BOUNDS_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsDataTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_OUT_OF_BOUNDS_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsDataTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_init_out_of_bounds(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_init_out_of_bounds_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryInitOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 106)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 106), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 106), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_init_out_of_bounds_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_init_out_of_bounds(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_init_out_of_bounds_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryInitOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 106)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 106), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 106), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_init_out_of_bounds_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_init_out_of_bounds(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().add_passive_data_segment(array_vector::<_, 65536>(RUN_WASM_MEMORY_INIT_OUT_OF_BOUNDS_DATA.p()));
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_INIT as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    // OK, copy the full data segment to memory.
    r.call(0, 0, WASM_PAGE_SIZE as u32);
    // Source range must not be out of bounds.
    check_eq!(0xDEADBEEF, r.call(0, 1, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(0, 1, kWasmPageSize)");
    check_eq!(0xDEADBEEF, r.call(0, 1000, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(0, 1000, kWasmPageSize)");
    check_eq!(0xDEADBEEF, r.call(0, WASM_PAGE_SIZE as u32, 1), c"0xDEADBEEF == r.Call(0, kWasmPageSize, 1)");
    // Destination range must not be out of bounds.
    check_eq!(0xDEADBEEF, r.call(1, 0, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(1, 0, kWasmPageSize)");
    check_eq!(0xDEADBEEF, r.call(1000, 0, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(1000, 0, kWasmPageSize)");
    check_eq!(0xDEADBEEF, r.call(WASM_PAGE_SIZE as u32, 0, 1), c"0xDEADBEEF == r.Call(kWasmPageSize, 0, 1)");
    // Copy 0 out-of-bounds fails if target is invalid.
    check_eq!(0xDEADBEEF, r.call((WASM_PAGE_SIZE + 1) as u32, 0, 0), c"0xDEADBEEF == r.Call(kWasmPageSize + 1, 0, 0)");
    check_eq!(0xDEADBEEF, r.call(0, (WASM_PAGE_SIZE + 1) as u32, 0), c"0xDEADBEEF == r.Call(0, kWasmPageSize + 1, 0)");
    // Make sure bounds aren't checked with 32-bit wrapping.
    check_eq!(0xDEADBEEF, r.call(1, 1, 0xFFFFFFFF), c"0xDEADBEEF == r.Call(1, 1, 0xFFFFFFFF)");
}

pub static RUN_WASM_MEMORY_INIT_OUT_OF_BOUNDS_DATA: rt::Const<[u8; WASM_PAGE_SIZE]> = rt::Const::new(rt::zeroed());

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_INIT_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryInitOutOfBoundsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_INIT_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryInitOutOfBoundsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_copy(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_copy_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 136)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 136), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 136), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_copy_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_copy(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_copy_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 136)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 136), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 136), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_copy_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_copy(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    let mem =
        r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_COPY as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    rt::memcpy_inline(
        mem.cast::<rt::c_void>(),
        RUN_WASM_MEMORY_COPY_INITIAL.p().cast::<rt::c_void>(),
        rt::len(RUN_WASM_MEMORY_COPY_INITIAL.p()),
    );
    // Copy from [1, 8] to [10, 16].
    check_eq_4!(0, r.call(10, 1, 8), c"0 == r.Call(10, 1, 8)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                0, 11, 22, 33, 44, 55, 66, 77, 0, 0, 11, 22, 33, 44, 55, 66, 77,
            ])))
            .0,
        ),
    );
    // Copy 0 bytes does nothing.
    check_eq_4!(0, r.call(10, 2, 0), c"0 == r.Call(10, 2, 0)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                0, 11, 22, 33, 44, 55, 66, 77, 0, 0, 11, 22, 33, 44, 55, 66, 77,
            ])))
            .0,
        ),
    );
    // Copy 0 at end of memory region is OK.
    check_eq_4!(0, r.call(WASM_PAGE_SIZE as u32, 0, 0), c"0 == r.Call(kWasmPageSize, 0, 0)");
    check_eq_4!(0, r.call(0, WASM_PAGE_SIZE as u32, 0), c"0 == r.Call(0, kWasmPageSize, 0)");
}

pub static RUN_WASM_MEMORY_COPY_INITIAL: rt::Const<[u8; 8]> = rt::Const::new([0, 11, 22, 33, 44, 55, 66, 77]);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest),
    pub setup: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest),
    pub setup: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_copy_overlapping(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OVERLAPPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_copy_overlapping_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OVERLAPPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryCopyOverlapping".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 163), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_copy_overlapping_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_copy_overlapping(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OVERLAPPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_copy_overlapping_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OVERLAPPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryCopyOverlapping".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 163), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_copy_overlapping_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_copy_overlapping(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    let mem =
        r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_COPY as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    rt::memcpy_inline(
        mem.cast::<rt::c_void>(),
        RUN_WASM_MEMORY_COPY_OVERLAPPING_INITIAL.p().cast::<rt::c_void>(),
        rt::len(RUN_WASM_MEMORY_COPY_OVERLAPPING_INITIAL.p()),
    );
    // Copy from [0, 3] -> [2, 5]. The copy must not overwrite 30 before copying
    // it (i.e. cannot copy forward in this case).
    check_eq_4!(0, r.call(2, 0, 3), c"0 == r.Call(2, 0, 3)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[10, 20, 10, 20, 30]))).0),
    );
    // Copy from [2, 5] -> [0, 3]. The copy must not write the first 10 (i.e.
    // cannot copy backward in this case).
    check_eq_4!(0, r.call(0, 2, 3), c"0 == r.Call(0, 2, 3)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[10, 20, 30, 20, 30]))).0),
    );
}

pub static RUN_WASM_MEMORY_COPY_OVERLAPPING_INITIAL: rt::Const<[u8; 3]> = rt::Const::new([10, 20, 30]);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OVERLAPPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OVERLAPPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OVERLAPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOverlappingTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OVERLAPPING_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOverlappingTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_copy_out_of_bounds_data(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_copy_out_of_bounds_data_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryCopyOutOfBoundsData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 184)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 184), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 184), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_copy_out_of_bounds_data_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_copy_out_of_bounds_data(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_copy_out_of_bounds_data_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryCopyOutOfBoundsData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 184)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 184), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 184), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_copy_out_of_bounds_data_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_copy_out_of_bounds_data(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    let mem =
        r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_COPY as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    rt::memcpy_inline(
        mem.cast::<rt::c_void>(),
        RUN_WASM_MEMORY_COPY_OUT_OF_BOUNDS_DATA_DATA.p().cast::<rt::c_void>(),
        rt::len(RUN_WASM_MEMORY_COPY_OUT_OF_BOUNDS_DATA_DATA.p()),
    );
    let last_5_bytes = (WASM_PAGE_SIZE - 5) as u32;
    check_memory_equals(
        r.builder(),
        last_5_bytes as usize,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[0, 0, 0, 0, 0]))).0),
    );
    check_eq!(0xDEADBEEF, r.call(last_5_bytes, 0, 6), c"0xDEADBEEF == r.Call(last_5_bytes, 0, 6)");
    check_memory_equals(
        r.builder(),
        last_5_bytes as usize,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[0, 0, 0, 0, 0]))).0),
    );
    r.builder().blank_memory();
    rt::memcpy_inline(
        mem.offset(last_5_bytes as isize).cast::<rt::c_void>(),
        RUN_WASM_MEMORY_COPY_OUT_OF_BOUNDS_DATA_DATA.p().cast::<rt::c_void>(),
        5usize,
    );
    check_eq!(
        0xDEADBEEF,
        r.call(0, last_5_bytes, WASM_PAGE_SIZE as u32),
        c"0xDEADBEEF == r.Call(0, last_5_bytes, kWasmPageSize)"
    );
    check_memory_equals(
        r.builder(),
        last_5_bytes as usize,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[11, 22, 33, 44, 55]))).0),
    );
    r.builder().blank_memory();
    rt::memcpy_inline(
        mem.offset(last_5_bytes as isize).cast::<rt::c_void>(),
        RUN_WASM_MEMORY_COPY_OUT_OF_BOUNDS_DATA_DATA.p().cast::<rt::c_void>(),
        5usize,
    );
    check_eq!(
        0xDEADBEEF,
        r.call(last_5_bytes, 0, WASM_PAGE_SIZE as u32),
        c"0xDEADBEEF == r.Call(last_5_bytes, 0, kWasmPageSize)"
    );
    check_memory_equals(
        r.builder(),
        last_5_bytes as usize,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[11, 22, 33, 44, 55]))).0),
    );
}

pub static RUN_WASM_MEMORY_COPY_OUT_OF_BOUNDS_DATA_DATA: rt::Const<[u8; 8]> =
    rt::Const::new([11, 22, 33, 44, 55, 66, 77, 88]);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OUT_OF_BOUNDS_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OUT_OF_BOUNDS_DATA_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OUT_OF_BOUNDS_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsDataTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OUT_OF_BOUNDS_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsDataTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_copy_out_of_bounds(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_copy_out_of_bounds_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryCopyOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 211)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 211), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 211), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_copy_out_of_bounds_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_copy_out_of_bounds(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_copy_out_of_bounds_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryCopyOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 211)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 211), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 211), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_copy_out_of_bounds_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_copy_out_of_bounds(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_COPY as u8,
        0,
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    // Copy full range is OK.
    check_eq_4!(0, r.call(0, 0, WASM_PAGE_SIZE as u32), c"0 == r.Call(0, 0, kWasmPageSize)");
    // Source range must not be out of bounds.
    check_eq!(0xDEADBEEF, r.call(0, 1, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(0, 1, kWasmPageSize)");
    check_eq!(0xDEADBEEF, r.call(0, 1000, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(0, 1000, kWasmPageSize)");
    check_eq!(0xDEADBEEF, r.call(0, WASM_PAGE_SIZE as u32, 1), c"0xDEADBEEF == r.Call(0, kWasmPageSize, 1)");
    // Destination range must not be out of bounds.
    check_eq!(0xDEADBEEF, r.call(1, 0, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(1, 0, kWasmPageSize)");
    check_eq!(0xDEADBEEF, r.call(1000, 0, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(1000, 0, kWasmPageSize)");
    check_eq!(0xDEADBEEF, r.call(WASM_PAGE_SIZE as u32, 0, 1), c"0xDEADBEEF == r.Call(kWasmPageSize, 0, 1)");
    // Copy 0 out-of-bounds fails if target is invalid.
    check_eq!(0xDEADBEEF, r.call((WASM_PAGE_SIZE + 1) as u32, 0, 0), c"0xDEADBEEF == r.Call(kWasmPageSize + 1, 0, 0)");
    check_eq!(0xDEADBEEF, r.call(0, (WASM_PAGE_SIZE + 1) as u32, 0), c"0xDEADBEEF == r.Call(0, kWasmPageSize + 1, 0)");
    // Make sure bounds aren't checked with 32-bit wrapping.
    check_eq!(0xDEADBEEF, r.call(1, 1, 0xFFFFFFFF), c"0xDEADBEEF == r.Call(1, 1, 0xFFFFFFFF)");
}

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_COPY_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryCopyOutOfBoundsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_COPY_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryCopyOutOfBoundsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_fill(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_fill_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryFill".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 239)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 239), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_fill_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_fill(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_fill_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryFill".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 239)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 239), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_fill_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_fill(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_FILL as u8,
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    check_eq_4!(0, r.call(1, 33, 5), c"0 == r.Call(1, 33, 5)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[0, 33, 33, 33, 33, 33]))).0),
    );
    check_eq_4!(0, r.call(4, 66, 4), c"0 == r.Call(4, 66, 4)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                0, 33, 33, 33, 66, 66, 66, 66,
            ])))
            .0,
        ),
    );
    // Fill 0 bytes does nothing.
    check_eq_4!(0, r.call(4, 66, 0), c"0 == r.Call(4, 66, 0)");
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[
                0, 33, 33, 33, 66, 66, 66, 66,
            ])))
            .0,
        ),
    );
    // Fill 0 at end of memory region is OK.
    check_eq_4!(0, r.call(WASM_PAGE_SIZE as u32, 66, 0), c"0 == r.Call(kWasmPageSize, 66, 0)");
}

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest),
    pub setup: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest),
    pub setup: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_fill_value_wraps_to_byte(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_VALUE_WRAPS_TO_BYTE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_fill_value_wraps_to_byte_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_VALUE_WRAPS_TO_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryFillValueWrapsToByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 261), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_fill_value_wraps_to_byte_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_fill_value_wraps_to_byte(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_VALUE_WRAPS_TO_BYTE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_fill_value_wraps_to_byte_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_VALUE_WRAPS_TO_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryFillValueWrapsToByte".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 261), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_fill_value_wraps_to_byte_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_fill_value_wraps_to_byte(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_FILL as u8,
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    check_eq_4!(0, r.call(0, 1000, 3), c"0 == r.Call(0, 1000, 3)");
    let expected: u8 = 232 & 255;
    check_memory_equals_followed_by_zeroes(
        r.builder(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expected, expected, expected]))).0,
        ),
    );
}

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_VALUE_WRAPS_TO_BYTE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_VALUE_WRAPS_TO_BYTE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_VALUE_WRAPS_TO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillValueWrapsToByteTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_VALUE_WRAPS_TO_BYTE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillValueWrapsToByteTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_fill_out_of_bounds_data(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_fill_out_of_bounds_data_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryFillOutOfBoundsData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 273)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 273), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_fill_out_of_bounds_data_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_fill_out_of_bounds_data(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_fill_out_of_bounds_data_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_OUT_OF_BOUNDS_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryFillOutOfBoundsData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 273)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 273), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 273), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_fill_out_of_bounds_data_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_fill_out_of_bounds_data(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_FILL as u8,
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    let v: u8 = 123;
    check_eq!(
        0xDEADBEEF,
        r.call((WASM_PAGE_SIZE - 5) as u32, v as u32, 999),
        c"0xDEADBEEF == r.Call(kWasmPageSize - 5, v, 999)"
    );
    check_memory_equals(
        r.builder(),
        WASM_PAGE_SIZE - 6,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::<u8>::of(&[0, 0, 0, 0, 0, 0]))).0),
    );
}

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_OUT_OF_BOUNDS_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_OUT_OF_BOUNDS_DATA_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_OUT_OF_BOUNDS_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsDataTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_OUT_OF_BOUNDS_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsDataTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_fill_out_of_bounds(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_fill_out_of_bounds_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_MemoryFillOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 284)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 284), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 284), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_memory_fill_out_of_bounds_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest {
    pub unsafe fn test_body(&self) { run_wasm_memory_fill_out_of_bounds(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_OUT_OF_BOUNDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_fill_out_of_bounds_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_OUT_OF_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_MemoryFillOutOfBounds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 284)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 284), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 284), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_memory_fill_out_of_bounds_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_memory_fill_out_of_bounds(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_FILL as u8,
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    let v: u8 = 123;
    // Destination range must not be out of bounds.
    check_eq!(0xDEADBEEF, r.call(1, v as u32, WASM_PAGE_SIZE as u32), c"0xDEADBEEF == r.Call(1, v, kWasmPageSize)");
    check_eq!(
        0xDEADBEEF,
        r.call(1000, v as u32, WASM_PAGE_SIZE as u32),
        c"0xDEADBEEF == r.Call(1000, v, kWasmPageSize)"
    );
    check_eq!(0xDEADBEEF, r.call(WASM_PAGE_SIZE as u32, v as u32, 1), c"0xDEADBEEF == r.Call(kWasmPageSize, v, 1)");
    // Fill 0 out-of-bounds still fails.
    check_eq!(
        0xDEADBEEF,
        r.call((WASM_PAGE_SIZE + 1) as u32, v as u32, 0),
        c"0xDEADBEEF == r.Call(kWasmPageSize + 1, v, 0)"
    );
    // Make sure bounds aren't checked with 32-bit wrapping.
    check_eq!(0xDEADBEEF, r.call(1, v as u32, 0xFFFFFFFF), c"0xDEADBEEF == r.Call(1, v, 0xFFFFFFFF)");
}

impl RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_OUT_OF_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_MEMORY_FILL_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffMemoryFillOutOfBoundsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_MEMORY_FILL_OUT_OF_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanMemoryFillOutOfBoundsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest {
    pub unsafe fn test_body(&self) { run_wasm_data_drop_twice(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_DATA_DROP_TWICE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_data_drop_twice_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_DATA_DROP_TWICE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_DataDropTwice".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 305)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 305), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 305), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_data_drop_twice_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest {
    pub unsafe fn test_body(&self) { run_wasm_data_drop_twice(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_DATA_DROP_TWICE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_data_drop_twice_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_DATA_DROP_TWICE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_DataDropTwice".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 305)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 305), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 305), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_data_drop_twice_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_data_drop_twice(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().add_passive_data_segment(array_vector::<_, 1>(RUN_WASM_DATA_DROP_TWICE_DATA.p()));
    r.build(initializer_list::of(&[
        NUMERIC_PREFIX as u8,
        EXPR_DATA_DROP as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        0,
    ]));
    check_eq_4!(0, r.call(), c"0 == r.Call()");
    check_eq_4!(0, r.call(), c"0 == r.Call()");
}

pub static RUN_WASM_DATA_DROP_TWICE_DATA: rt::Const<[u8; 1]> = rt::Const::new(rt::zeroed());

impl RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_DATA_DROP_TWICE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_DATA_DROP_TWICE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest),
    pub setup:
        unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_DATA_DROP_TWICE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffDataDropTwiceTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest),
    pub setup:
        unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_DATA_DROP_TWICE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanDataDropTwiceTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest {
    pub unsafe fn test_body(&self) { run_wasm_data_drop_then_memory_init(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_DATA_DROP_THEN_MEMORY_INIT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_data_drop_then_memory_init_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_DATA_DROP_THEN_MEMORY_INIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_DataDropThenMemoryInit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 316)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 316), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 316), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_data_drop_then_memory_init_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest {
    pub unsafe fn test_body(&self) { run_wasm_data_drop_then_memory_init(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_DATA_DROP_THEN_MEMORY_INIT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_data_drop_then_memory_init_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_DATA_DROP_THEN_MEMORY_INIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_DataDropThenMemoryInit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 316)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 316), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 316), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_data_drop_then_memory_init_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_data_drop_then_memory_init(execution_tier: TestExecutionTier) {
    rt::object!(r = WasmRunner0::<u32>::construct(execution_tier));
    r.builder().add_memory(WASM_PAGE_SIZE as u32, SharedFlag::new(false), AddressType::I32, optional_2::new());
    r.builder().add_passive_data_segment(array_vector::<_, 10>(RUN_WASM_DATA_DROP_THEN_MEMORY_INIT_DATA.p()));
    r.build(initializer_list::of(&[
        NUMERIC_PREFIX as u8,
        EXPR_DATA_DROP as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        1 & (1u8 << 7).wrapping_sub(1),
        EXPR_I32_CONST as u8,
        2 & (1u8 << 7).wrapping_sub(1),
        NUMERIC_PREFIX as u8,
        EXPR_MEMORY_INIT as u8,
        0 & (1u8 << 7).wrapping_sub(1),
        0,
        EXPR_I32_CONST as u8,
        0,
    ]));
    check_eq!(0xDEADBEEF, r.call(), c"0xDEADBEEF == r.Call()");
}

pub static RUN_WASM_DATA_DROP_THEN_MEMORY_INIT_DATA: rt::Const<[u8; 10]> =
    rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

impl RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_DATA_DROP_THEN_MEMORY_INIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_DATA_DROP_THEN_MEMORY_INIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_DATA_DROP_THEN_MEMORY_INIT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffDataDropThenMemoryInitTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_DATA_DROP_THEN_MEMORY_INIT_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanDataDropThenMemoryInitTestVtable {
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

pub unsafe fn test_table_copy_inbounds(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    let table_size: u32 = 5;
    // Add 10 function tables, even though we only test one table.
    for _ in 0..10i32 {
        r.builder().add_indirect_function_table(Ptr::null(), table_size, WASM_FUNC_REF.to_value_type());
    }
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_TABLE_COPY as u8,
        table_dst as u8,
        table_src as u8,
        EXPR_I32_CONST as u8,
        0,
    ]));
    let mut i: u32 = 0;
    while i <= table_size {
        r.check_call_via_js(0.0, 0, 0, i); // nop
        r.check_call_via_js(0.0, 0, i, table_size - i);
        r.check_call_via_js(0.0, i, 0, table_size - i);
        i += 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_inbounds_from0_to0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM0_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_inbounds_from0_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM0_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyInboundsFrom0To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 347), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_inbounds_from0_to0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_inbounds_from0_to0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM0_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_inbounds_from0_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM0_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyInboundsFrom0To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 347)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 347), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 347), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_inbounds_from0_to0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_inbounds_from0_to0(execution_tier: TestExecutionTier) {
    test_table_copy_inbounds(execution_tier, 0, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM0_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM0_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM0_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom0To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM0_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom0To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_inbounds_from3_to0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM3_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_inbounds_from3_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM3_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyInboundsFrom3To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 351)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 351), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 351), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_inbounds_from3_to0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_inbounds_from3_to0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM3_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_inbounds_from3_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM3_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyInboundsFrom3To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 351)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 351), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 351), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_inbounds_from3_to0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_inbounds_from3_to0(execution_tier: TestExecutionTier) {
    test_table_copy_inbounds(execution_tier, 3, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM3_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM3_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM3_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom3To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM3_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom3To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_inbounds_from5_to9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM5_TO9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_inbounds_from5_to9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM5_TO9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyInboundsFrom5To9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 355)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 355), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 355), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_inbounds_from5_to9_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_inbounds_from5_to9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM5_TO9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_inbounds_from5_to9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM5_TO9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyInboundsFrom5To9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 355)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 355), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 355), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_inbounds_from5_to9_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_inbounds_from5_to9(execution_tier: TestExecutionTier) {
    test_table_copy_inbounds(execution_tier, 5, 9);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM5_TO9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM5_TO9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM5_TO9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom5To9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM5_TO9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom5To9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_inbounds_from6_to6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM6_TO6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_inbounds_from6_to6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM6_TO6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyInboundsFrom6To6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 359)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 359), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 359), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_inbounds_from6_to6_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_inbounds_from6_to6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM6_TO6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_inbounds_from6_to6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM6_TO6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyInboundsFrom6To6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 359)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 359), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 359), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_inbounds_from6_to6_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_inbounds_from6_to6(execution_tier: TestExecutionTier) {
    test_table_copy_inbounds(execution_tier, 6, 6);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM6_TO6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM6_TO6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_INBOUNDS_FROM6_TO6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyInboundsFrom6To6TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_INBOUNDS_FROM6_TO6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyInboundsFrom6To6TestVtable {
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

pub unsafe fn check_table(
    isolate: Ptr<Isolate>,
    table: DirectHandle<WasmTableObject>,
    args: DirectHandle<Object, Handle<Object>>,
    args_2: DirectHandle<Object, Handle<Object>>,
    args_3: DirectHandle<Object, Handle<Object>>,
    args_4: DirectHandle<Object, Handle<Object>>,
    args_5: DirectHandle<Object, Handle<Object>>,
) {
    let args_length: u32 = 5;
    check_eq_4!(table.current_length(), args_length, c"table->current_length() == args_length");
    let mut handles: [DirectHandle<Object, Handle<Object>>; 5] = [args, args_2, args_3, args_4, args_5];
    for i in 0..args_length {
        check!(
            WasmTableObject::get(isolate, table, i).is_identical_to_direct_handle(
                *handles.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(i as isize)
            ),
            c"WasmTableObject::Get(isolate, table, i).is_identical_to(handles[i])"
        );
    }
}

pub unsafe fn check_table_call(
    isolate: Ptr<Isolate>,
    table: DirectHandle<WasmTableObject>,
    r: Ptr<WasmRunner3<u32, u32, u32>>,
    function_index: u32,
    args: f64,
    args_2: f64,
    args_3: f64,
    args_4: f64,
    args_5: f64,
) {
    let args_length: u32 = 5;
    check_eq_4!(table.current_length(), args_length, c"table->current_length() == args_length");
    let mut expected: [f64; 5] = [args, args_2, args_3, args_4, args_5];
    for i in 0..args_length {
        let mut buffer: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_number(isolate.factory().new_number_young(i as f64))];
        r.check_call_apply_via_js(
            *expected.p().cast::<f64>().offset(i as isize),
            function_index,
            vector_of_2(buffer.p()).to_vector(),
        );
    }
}

pub unsafe fn test_table_copy_elems(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    let table_size: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index = r.builder().add_signature(TestSignatures::i_v());
    for i in 0..table_size {
        let fn_ = r.new_function_function_sig(TestSignatures::i_v(), c"f".p());
        fn_.build(initializer_list::of(&[EXPR_I32_CONST as u8, (i & (1u32 << 7).wrapping_sub(1)) as u8]));
        fn_.set_sig_index(sig_index);
        *function_indexes.cast::<u16>().offset(i as isize).m() = fn_.function_index() as u16;
    }
    for _ in 0..10i32 {
        r.builder().add_indirect_function_table(function_indexes.cast(), table_size, WASM_FUNC_REF.to_value_type());
    }
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_TABLE_COPY as u8,
        table_dst as u8,
        table_src as u8,
        EXPR_I32_CONST as u8,
        0,
    ]));
    r.builder().initialize_wrapper_cache();
    let table = handle::<_, Handle_2<WasmTableObject>>(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
            r.builder().trusted_instance_data().tables().get(table_dst as u32),
        ),
        isolate,
    );
    r.check_call_via_js(0.0, 0, 0, table_size);
    let f0 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 0);
    let f1 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 1);
    let f2 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 2);
    let f3 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 3);
    let f4 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 4);
    if table_dst == table_src {
        check_table(isolate, DirectHandle::from_handle(table), f0, f1, f2, f3, f4);
        r.check_call_via_js(0.0, 0, 1, 1);
        check_table(isolate, DirectHandle::from_handle(table), f1, f1, f2, f3, f4);
        r.check_call_via_js(0.0, 0, 1, 2);
        check_table(isolate, DirectHandle::from_handle(table), f1, f2, f2, f3, f4);
        r.check_call_via_js(0.0, 3, 0, 2);
        check_table(isolate, DirectHandle::from_handle(table), f1, f2, f2, f1, f2);
        r.check_call_via_js(0.0, 1, 0, 2);
        check_table(isolate, DirectHandle::from_handle(table), f1, f1, f2, f1, f2);
    } else {
        check_table(isolate, DirectHandle::from_handle(table), f0, f1, f2, f3, f4);
        r.check_call_via_js(0.0, 0, 1, 1);
        check_table(isolate, DirectHandle::from_handle(table), f1, f1, f2, f3, f4);
        r.check_call_via_js(0.0, 0, 1, 2);
        check_table(isolate, DirectHandle::from_handle(table), f1, f2, f2, f3, f4);
        r.check_call_via_js(0.0, 3, 0, 2);
        check_table(isolate, DirectHandle::from_handle(table), f1, f2, f2, f0, f1);
        r.check_call_via_js(0.0, 1, 0, 2);
        check_table(isolate, DirectHandle::from_handle(table), f1, f0, f1, f0, f1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_elems_from0_to0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM0_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_elems_from0_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM0_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyElemsFrom0To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 449)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 449), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 449), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_elems_from0_to0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_elems_from0_to0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM0_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_elems_from0_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM0_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyElemsFrom0To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 449)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 449), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 449), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_elems_from0_to0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_elems_from0_to0(execution_tier: TestExecutionTier) {
    test_table_copy_elems(execution_tier, 0, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM0_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM0_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM0_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom0To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM0_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom0To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_elems_from3_to0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM3_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_elems_from3_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM3_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyElemsFrom3To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 453)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 453), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 453), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_elems_from3_to0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_elems_from3_to0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM3_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_elems_from3_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM3_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyElemsFrom3To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 453)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 453), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 453), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_elems_from3_to0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_elems_from3_to0(execution_tier: TestExecutionTier) {
    test_table_copy_elems(execution_tier, 3, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM3_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM3_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM3_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom3To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM3_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom3To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_elems_from5_to9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM5_TO9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_elems_from5_to9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM5_TO9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyElemsFrom5To9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 457)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 457), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 457), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_elems_from5_to9_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_elems_from5_to9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM5_TO9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_elems_from5_to9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM5_TO9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyElemsFrom5To9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 457)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 457), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 457), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_elems_from5_to9_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_elems_from5_to9(execution_tier: TestExecutionTier) {
    test_table_copy_elems(execution_tier, 5, 9);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM5_TO9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM5_TO9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM5_TO9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom5To9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM5_TO9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom5To9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_elems_from6_to6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM6_TO6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_elems_from6_to6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM6_TO6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyElemsFrom6To6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 461)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 461), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 461), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_elems_from6_to6_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_elems_from6_to6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM6_TO6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_elems_from6_to6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM6_TO6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyElemsFrom6To6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 461)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 461), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 461), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_elems_from6_to6_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_elems_from6_to6(execution_tier: TestExecutionTier) {
    test_table_copy_elems(execution_tier, 6, 6);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM6_TO6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM6_TO6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_ELEMS_FROM6_TO6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyElemsFrom6To6TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_ELEMS_FROM6_TO6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyElemsFrom6To6TestVtable {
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

pub unsafe fn test_table_copy_calls(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    let table_size: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index = r.builder().add_signature(TestSignatures::i_v());
    for i in 0..table_size {
        let fn_ = r.new_function_function_sig(TestSignatures::i_v(), c"f".p());
        fn_.build(initializer_list::of(&[EXPR_I32_CONST as u8, (i & (1u32 << 7).wrapping_sub(1)) as u8]));
        fn_.set_sig_index(sig_index);
        *function_indexes.cast::<u16>().offset(i as isize).m() = fn_.function_index() as u16;
    }
    for _ in 0..10i32 {
        r.builder().add_indirect_function_table(function_indexes.cast(), table_size, WASM_FUNC_REF.to_value_type());
    }
    let call = r.new_function_function_sig(TestSignatures::i_i(), c"call".p());
    call.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_CALL_INDIRECT as u8,
        to_byte_module_type_index(sig_index),
        table_dst as u8,
    ]));
    let call_index = call.function_index();
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_TABLE_COPY as u8,
        table_dst as u8,
        table_src as u8,
        EXPR_I32_CONST as u8,
        0,
    ]));
    let table = handle::<_, Handle_2<WasmTableObject>>(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
            r.builder().trusted_instance_data().tables().get(table_dst as u32),
        ),
        isolate,
    );
    if table_dst == table_src {
        check_table_call(isolate, DirectHandle::from_handle(table), r, call_index, 0.0, 1.0, 2.0, 3.0, 4.0);
        r.check_call_via_js(0.0, 0, 1, 1);
        check_table_call(isolate, DirectHandle::from_handle(table), r, call_index, 1.0, 1.0, 2.0, 3.0, 4.0);
        r.check_call_via_js(0.0, 0, 1, 2);
        check_table_call(isolate, DirectHandle::from_handle(table), r, call_index, 1.0, 2.0, 2.0, 3.0, 4.0);
        r.check_call_via_js(0.0, 3, 0, 2);
        check_table_call(isolate, DirectHandle::from_handle(table), r, call_index, 1.0, 2.0, 2.0, 1.0, 2.0);
    } else {
        check_table_call(isolate, DirectHandle::from_handle(table), r, call_index, 0.0, 1.0, 2.0, 3.0, 4.0);
        r.check_call_via_js(0.0, 0, 1, 1);
        check_table_call(isolate, DirectHandle::from_handle(table), r, call_index, 1.0, 1.0, 2.0, 3.0, 4.0);
        r.check_call_via_js(0.0, 0, 1, 2);
        check_table_call(isolate, DirectHandle::from_handle(table), r, call_index, 1.0, 2.0, 2.0, 3.0, 4.0);
        r.check_call_via_js(0.0, 3, 0, 2);
        check_table_call(isolate, DirectHandle::from_handle(table), r, call_index, 1.0, 2.0, 2.0, 0.0, 1.0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_calls_to0_from0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO0_FROM0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_calls_to0_from0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO0_FROM0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyCallsTo0From0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 519)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 519), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 519), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_calls_to0_from0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_calls_to0_from0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO0_FROM0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_calls_to0_from0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO0_FROM0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyCallsTo0From0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 519)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 519), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 519), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_calls_to0_from0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_calls_to0_from0(execution_tier: TestExecutionTier) {
    test_table_copy_calls(execution_tier, 0, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO0_FROM0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO0_FROM0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO0_FROM0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo0From0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO0_FROM0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo0From0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_calls_to3_from0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO3_FROM0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_calls_to3_from0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO3_FROM0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyCallsTo3From0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 523)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 523), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 523), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_calls_to3_from0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_calls_to3_from0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO3_FROM0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_calls_to3_from0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO3_FROM0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyCallsTo3From0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 523)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 523), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 523), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_calls_to3_from0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_calls_to3_from0(execution_tier: TestExecutionTier) {
    test_table_copy_calls(execution_tier, 3, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO3_FROM0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO3_FROM0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO3_FROM0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo3From0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO3_FROM0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo3From0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_calls_to5_from9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO5_FROM9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_calls_to5_from9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO5_FROM9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyCallsTo5From9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 527)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 527), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 527), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_calls_to5_from9_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_calls_to5_from9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO5_FROM9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_calls_to5_from9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO5_FROM9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyCallsTo5From9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 527)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 527), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 527), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_calls_to5_from9_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_calls_to5_from9(execution_tier: TestExecutionTier) {
    test_table_copy_calls(execution_tier, 5, 9);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO5_FROM9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO5_FROM9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO5_FROM9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo5From9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO5_FROM9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo5From9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_calls_to6_from6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO6_FROM6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_calls_to6_from6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO6_FROM6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyCallsTo6From6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 531)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 531), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 531), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_calls_to6_from6_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_calls_to6_from6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO6_FROM6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_calls_to6_from6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO6_FROM6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyCallsTo6From6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 531)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 531), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 531), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_calls_to6_from6_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_calls_to6_from6(execution_tier: TestExecutionTier) {
    test_table_copy_calls(execution_tier, 6, 6);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO6_FROM6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO6_FROM6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_CALLS_TO6_FROM6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyCallsTo6From6TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_CALLS_TO6_FROM6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyCallsTo6From6TestVtable {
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

pub unsafe fn test_table_copy_oob_writes(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    let table_size: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index = r.builder().add_signature(TestSignatures::i_v());
    for i in 0..table_size {
        let fn_ = r.new_function_function_sig(TestSignatures::i_v(), c"f".p());
        fn_.build(initializer_list::of(&[EXPR_I32_CONST as u8, (i & (1u32 << 7).wrapping_sub(1)) as u8]));
        fn_.set_sig_index(sig_index);
        *function_indexes.cast::<u16>().offset(i as isize).m() = fn_.function_index() as u16;
    }
    for _ in 0..10i32 {
        r.builder().add_indirect_function_table(function_indexes.cast(), table_size, WASM_FUNC_REF.to_value_type());
    }
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_TABLE_COPY as u8,
        table_dst as u8,
        table_src as u8,
        EXPR_I32_CONST as u8,
        0,
    ]));
    r.builder().initialize_wrapper_cache();
    let table = handle::<_, Handle_2<WasmTableObject>>(
        cast::<WasmTableObject, Object, _, Tagged<WasmTableObject>>(
            r.builder().trusted_instance_data().tables().get(table_dst as u32),
        ),
        isolate,
    );
    // Fill the dst table with values from the src table, to make checks easier.
    r.check_call_via_js(0.0, 0, 0, table_size);
    let f0 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 0);
    let f1 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 1);
    let f2 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 2);
    let f3 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 3);
    let f4 = WasmTableObject::get(isolate, DirectHandle::from_handle(table), 4);
    check_table(isolate, DirectHandle::from_handle(table), f0, f1, f2, f3, f4);
    // Failing table.copy should not have any effect.
    r.check_call_via_js(3735928559.0, 3, 0, 3);
    check_table(isolate, DirectHandle::from_handle(table), f0, f1, f2, f3, f4);
    r.check_call_via_js(3735928559.0, 0, 4, 2);
    check_table(isolate, DirectHandle::from_handle(table), f0, f1, f2, f3, f4);
    r.check_call_via_js(3735928559.0, 3, 0, 99);
    check_table(isolate, DirectHandle::from_handle(table), f0, f1, f2, f3, f4);
    r.check_call_via_js(3735928559.0, 0, 1, 99);
    check_table(isolate, DirectHandle::from_handle(table), f0, f1, f2, f3, f4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob_writes_from0_to0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM0_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob_writes_from0_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM0_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyOobWritesFrom0To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 590)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 590), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 590), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob_writes_from0_to0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob_writes_from0_to0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM0_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob_writes_from0_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM0_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyOobWritesFrom0To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 590)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 590), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 590), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob_writes_from0_to0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_oob_writes_from0_to0(execution_tier: TestExecutionTier) {
    test_table_copy_oob_writes(execution_tier, 0, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM0_TO0_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM0_TO0_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM0_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom0To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM0_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom0To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob_writes_from3_to0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM3_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob_writes_from3_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM3_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyOobWritesFrom3To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 594)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 594), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 594), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob_writes_from3_to0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob_writes_from3_to0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM3_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob_writes_from3_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM3_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyOobWritesFrom3To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 594)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 594), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 594), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob_writes_from3_to0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_oob_writes_from3_to0(execution_tier: TestExecutionTier) {
    test_table_copy_oob_writes(execution_tier, 3, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM3_TO0_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM3_TO0_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM3_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom3To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM3_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom3To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob_writes_from5_to9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM5_TO9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob_writes_from5_to9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM5_TO9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyOobWritesFrom5To9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 598), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob_writes_from5_to9_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob_writes_from5_to9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM5_TO9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob_writes_from5_to9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM5_TO9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyOobWritesFrom5To9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 598)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 598), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 598), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob_writes_from5_to9_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_oob_writes_from5_to9(execution_tier: TestExecutionTier) {
    test_table_copy_oob_writes(execution_tier, 5, 9);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM5_TO9_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM5_TO9_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM5_TO9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom5To9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM5_TO9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom5To9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob_writes_from6_to6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM6_TO6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob_writes_from6_to6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM6_TO6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyOobWritesFrom6To6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 602)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 602), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 602), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob_writes_from6_to6_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob_writes_from6_to6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM6_TO6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob_writes_from6_to6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM6_TO6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyOobWritesFrom6To6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 602)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 602), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 602), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob_writes_from6_to6_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_oob_writes_from6_to6(execution_tier: TestExecutionTier) {
    test_table_copy_oob_writes(execution_tier, 6, 6);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM6_TO6_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM6_TO6_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB_WRITES_FROM6_TO6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOobWritesFrom6To6TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB_WRITES_FROM6_TO6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOobWritesFrom6To6TestVtable {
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

pub unsafe fn test_table_copy_oob1(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    rt::object!(r = WasmRunner3::<u32, u32, u32>::construct(execution_tier));
    let table_size: u32 = 5;
    for _ in 0..10i32 {
        r.builder().add_indirect_function_table(Ptr::null(), table_size, WASM_FUNC_REF.to_value_type());
    }
    r.build(initializer_list::of(&[
        EXPR_LOCAL_GET as u8,
        0,
        EXPR_LOCAL_GET as u8,
        1,
        EXPR_LOCAL_GET as u8,
        2,
        NUMERIC_PREFIX as u8,
        EXPR_TABLE_COPY as u8,
        table_dst as u8,
        table_src as u8,
        EXPR_I32_CONST as u8,
        0,
    ]));
    r.check_call_via_js(0.0, 0, 0, 1); // nop
    r.check_call_via_js(0.0, 0, 0, table_size); // nop
    r.check_call_via_js(3735928559.0, 0, 0, table_size + 1);
    r.check_call_via_js(3735928559.0, 1, 0, table_size);
    r.check_call_via_js(3735928559.0, 0, 1, table_size);
    let mut big: u32 = 1000000;
    r.check_call_via_js(3735928559.0, big, 0, 0);
    r.check_call_via_js(3735928559.0, 0, big, 0);
    let mut big: u32 = u32::MAX;
    while big > 1000 {
        r.check_call_via_js(3735928559.0, big, 0, 1);
        r.check_call_via_js(3735928559.0, 0, big, 1);
        r.check_call_via_js(3735928559.0, 0, 0, big);
        big >>= 1;
    }
    let mut big: u32 = 0xfffffc18;
    while big != 0 {
        r.check_call_via_js(3735928559.0, big, 0, 1);
        r.check_call_via_js(3735928559.0, 0, big, 1);
        r.check_call_via_js(3735928559.0, 0, 0, big);
        big <<= 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob1_from0_to0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM0_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob1_from0_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM0_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyOob1From0To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 644)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 644), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 644), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob1_from0_to0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob1_from0_to0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM0_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob1_from0_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM0_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyOob1From0To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 644)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 644), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 644), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob1_from0_to0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_oob1_from0_to0(execution_tier: TestExecutionTier) {
    test_table_copy_oob1(execution_tier, 0, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM0_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM0_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM0_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From0To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM0_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From0To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob1_from3_to0(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM3_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob1_from3_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM3_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyOob1From3To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 648)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 648), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 648), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob1_from3_to0_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob1_from3_to0(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM3_TO0_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob1_from3_to0_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM3_TO0_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyOob1From3To0".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 648)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 648), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 648), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob1_from3_to0_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_oob1_from3_to0(execution_tier: TestExecutionTier) {
    test_table_copy_oob1(execution_tier, 3, 0);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM3_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM3_TO0_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM3_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From3To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM3_TO0_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From3To0TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob1_from5_to9(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM5_TO9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob1_from5_to9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM5_TO9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyOob1From5To9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 652)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 652), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 652), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob1_from5_to9_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob1_from5_to9(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM5_TO9_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob1_from5_to9_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM5_TO9_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyOob1From5To9".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 652)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 652), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 652), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob1_from5_to9_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_oob1_from5_to9(execution_tier: TestExecutionTier) {
    test_table_copy_oob1(execution_tier, 5, 9);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM5_TO9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM5_TO9_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM5_TO9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From5To9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM5_TO9_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From5To9TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob1_from6_to6(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM6_TO6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob1_from6_to6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM6_TO6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmLiftoff_TableCopyOob1From6To6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 656)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 656), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 656), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test>::new_run_wasm_bulk_memory_test_run_wasm_liftoff_table_copy_oob1_from6_to6_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test {
    pub base: WasmExecutionTestBase,
}

rt::derives!(RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test, base: WasmExecutionTestBase);

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test {
    pub unsafe fn test_body(&self) { run_wasm_table_copy_oob1_from6_to6(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM6_TO6_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob1_from6_to6_test_test_info() {
    *RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM6_TO6_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunWasmBulkMemoryTest".p(), rt::zeroed!(allocator<i8>))).0), c"RunWasmTurbofan_TableCopyOob1From6To6".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 656)).0), get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 656), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".p(), 656), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test>(TestFactoryImpl::<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test>::new_run_wasm_bulk_memory_test_run_wasm_turbofan_table_copy_oob1_from6_to6_test())).0).release().cast())
    };
}

pub unsafe fn run_wasm_table_copy_oob1_from6_to6(execution_tier: TestExecutionTier) {
    test_table_copy_oob1(execution_tier, 6, 6);
}

impl RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM6_TO6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

impl RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmExecutionTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM6_TO6_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmExecutionTestBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_LIFTOFF_TABLE_COPY_OOB1_FROM6_TO6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmLiftoffTableCopyOob1From6To6TestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6TestVtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test),
    pub set_up: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test),
    pub tear_down: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test),
    pub test_body: unsafe fn(*mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test),
    pub setup: unsafe fn(
        *mut RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_BULK_MEMORY_TEST_RUN_WASM_TURBOFAN_TABLE_COPY_OOB1_FROM6_TO6_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunWasmBulkMemoryTestRunWasmTurbofanTableCopyOob1From6To6TestVtable {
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
