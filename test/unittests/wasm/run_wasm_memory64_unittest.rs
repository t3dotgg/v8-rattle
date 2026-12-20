// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-memory64-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrRunWasmMemory64TestRunWasmLiftoffInitExpressionTest, UniquePtrRunWasmMemory64TestRunWasmLiftoffLoadTest,
    UniquePtrRunWasmMemory64TestRunWasmLiftoffMemoryGrowTest, UniquePtrRunWasmMemory64TestRunWasmLiftoffMemorySizeTest,
    UniquePtrRunWasmMemory64TestRunWasmTurbofanInitExpressionTest, UniquePtrRunWasmMemory64TestRunWasmTurbofanLoadTest,
    UniquePtrRunWasmMemory64TestRunWasmTurbofanMemoryGrowTest,
    UniquePtrRunWasmMemory64TestRunWasmTurbofanMemorySizeTest, allocator, make_unique,
};
use crate::lib::optional::optional;
use crate::lib::string::string;
use crate::src::base::logging::{cmp_eq_impl_i32_2, cmp_eq_impl_i32_usize, fatal, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::vector_of_array_2;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::logging::cmp_eq_impl_isize_3;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::tagged_impl::print;
use crate::src::wasm::wasm_constants::{
    DATA_SECTION_CODE, LimitsFlags, MEMORY_SECTION_CODE, WASM_MAGIC, WASM_PAGE_SIZE, WASM_VERSION,
};
use crate::src::wasm::wasm_module::AddressType;
use crate::src::wasm::wasm_opcodes::{EXPR_END, EXPR_I64_CONST, EXPR_LOCAL_GET, EXPR_MEMORY_GROW, EXPR_MEMORY_SIZE};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::wasm::wasm_macro_gen::{entry_count, load_store_opcode_of};
use crate::test_::common::wasm::wasm_module_runner::compile_and_instantiate_for_testing;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner, CommonWasmRunner0, CreateSig, TestExecutionTier, TestingModuleBuilder, WasmRunnerBase,
    check_trap_2, test_execution_tier,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_execution_test_base;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner, WasmRunner0};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64Runner<ReturnType, ParamTypes0> {
    pub base: WasmRunner<ReturnType, ParamTypes0>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0)>,
}

impl<ReturnType: Copy, ParamTypes0: Copy> Memory64Runner<ReturnType, ParamTypes0> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmRunner::<ReturnType, ParamTypes0>::destroy(this as *mut WasmRunner<ReturnType, ParamTypes0>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier)
    where
        WasmRunnerBase: CreateSig<ReturnType, ParamTypes0>,
    {
        WasmRunner::<ReturnType, ParamTypes0>::construct_mutrtcvoid(
            this as *mut WasmRunner<ReturnType, ParamTypes0>,
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            rt::literal(b"main\0"),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64RunnerUsize {
    pub base: WasmRunner0<usize>,
}

impl Memory64RunnerUsize {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmRunner0::<usize>::destroy(this as *mut WasmRunner0<usize>); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, execution_tier: TestExecutionTier) {
        WasmRunner0::<usize>::construct_mutrtcvoid(
            this as *mut WasmRunner0<usize>,
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            rt::literal(b"main\0"),
        );
    }

    #[inline]
    pub unsafe fn add_memory_elems(this: *mut Self, count: u32) -> *mut u8 {
        TestingModuleBuilder::add_memory_elems_u8(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            count,
            AddressType::I64,
        )
    }
}

impl Memory64Runner<u32, usize> {
    #[inline]
    pub unsafe fn add_memory_elems(this: *mut Self, count: u32) -> *mut u32 {
        TestingModuleBuilder::add_memory_elems::<u32>(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            count,
            AddressType::I64,
        )
    }
}

impl Memory64Runner<isize, isize> {
    #[inline]
    pub unsafe fn add_memory(this: *mut Self, size: u32, max_size: usize, shared: SharedFlag) -> *mut u8 {
        TestingModuleBuilder::add_memory(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            size,
            shared,
            AddressType::I64,
            optional::<usize>::from_v_ref(max_size),
        )
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> rt::Destroy for Memory64Runner<ReturnType, ParamTypes0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Memory64Runner<ReturnType, ParamTypes0>) {
        Memory64Runner::<ReturnType, ParamTypes0>::destroy(this)
    }
}

impl rt::Destroy for Memory64RunnerUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut Memory64RunnerUsize) { Memory64RunnerUsize::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmLiftoffLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmMemory64TestRunWasmLiftoffLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_load(test_execution_tier::LIFTOFF); }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_Load".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 34)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 34), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 34), UniquePtrRunWasmMemory64TestRunWasmLiftoffLoadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmMemory64TestRunWasmLiftoffLoadTest>, UniquePtrRunWasmMemory64TestRunWasmLiftoffLoadTest>(TestFactoryImpl::<RunWasmMemory64TestRunWasmLiftoffLoadTest>::new_run_wasm_memory64_test_run_wasm_liftoff_load_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmTurbofanLoadTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmMemory64TestRunWasmTurbofanLoadTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_load(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_wasm_memory64_test_run_wasm_turbofan_load_test_test_info() {
    *RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_LOAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_Load".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 34)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 34), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 34), UniquePtrRunWasmMemory64TestRunWasmTurbofanLoadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmMemory64TestRunWasmTurbofanLoadTest>, UniquePtrRunWasmMemory64TestRunWasmTurbofanLoadTest>(TestFactoryImpl::<RunWasmMemory64TestRunWasmTurbofanLoadTest>::new_run_wasm_memory64_test_run_wasm_turbofan_load_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_load(execution_tier: TestExecutionTier) {
    rt::object!(r = Memory64Runner::<u32, usize>::construct(execution_tier));
    let memory = Memory64Runner::<u32, usize>::add_memory_elems(r, (WASM_PAGE_SIZE / size_of::<i32>()) as u32);
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, load_store_opcode_of(MachineType::Int32(), false) as u8, 0, 0]),
    );
    let _cmp = cmp_eq_impl_i32_2(0, CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, 0));
    rt::check!(_cmp, v8_fatal, c"0 == r.Call(0)");
    *memory.add(0) = 0x12345678;
    let _cmp =
        cmp_eq_impl_i32_2(0x12345678, CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, 0));
    rt::check!(_cmp, v8_fatal, c"0x12345678 == r.Call(0)");
    let _cmp =
        cmp_eq_impl_i32_2(0x123456, CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, 1));
    rt::check!(_cmp, v8_fatal, c"0x123456 == r.Call(1)");
    let _cmp =
        cmp_eq_impl_i32_2(0x1234, CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, 2));
    rt::check!(_cmp, v8_fatal, c"0x1234 == r.Call(2)");
    let _cmp = cmp_eq_impl_i32_2(0x12, CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, 3));
    rt::check!(_cmp, v8_fatal, c"0x12 == r.Call(3)");
    let _cmp = cmp_eq_impl_i32_2(0, CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, 4));
    rt::check!(_cmp, v8_fatal, c"0x0 == r.Call(4)");
    check_trap_2!(
        &CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, usize::MAX),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(-1))) & 0xFFFFFFFF"
    );
    check_trap_2!(
        &CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, WASM_PAGE_SIZE),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(kWasmPageSize))) & 0xFFFFFFFF"
    );
    check_trap_2!(
        &CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, WASM_PAGE_SIZE - 3),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(kWasmPageSize - 3))) & 0xFFFFFFFF"
    );
    let _cmp = cmp_eq_impl_i32_2(
        0,
        CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, WASM_PAGE_SIZE - 4),
    );
    rt::check!(_cmp, v8_fatal, c"0x0 == r.Call(kWasmPageSize - 4)");
    check_trap_2!(
        &CommonWasmRunner::<u32, usize>::call(r as *mut CommonWasmRunner<u32, usize>, 1 << 32),
        c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(uint64_t{1} << 32))) & 0xFFFFFFFF"
    );
}

impl RunWasmMemory64TestRunWasmLiftoffLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmMemory64TestRunWasmTurbofanLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_LOAD_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmLiftoffLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffLoadTest),
    pub delete: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffLoadTest),
    pub set_up: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffLoadTest),
    pub test_body: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffLoadTest),
    pub setup: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64TestRunWasmLiftoffLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64TestRunWasmLiftoffLoadTestVtable {
        destroy: RunWasmMemory64TestRunWasmLiftoffLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmMemory64TestRunWasmLiftoffLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmMemory64TestRunWasmLiftoffLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmTurbofanLoadTestVtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanLoadTest),
    pub delete: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanLoadTest),
    pub set_up: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanLoadTest),
    pub tear_down: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanLoadTest),
    pub test_body: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanLoadTest),
    pub setup: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_LOAD_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64TestRunWasmTurbofanLoadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64TestRunWasmTurbofanLoadTestVtable {
        destroy: RunWasmMemory64TestRunWasmTurbofanLoadTest::destroy,
        delete: |p0| unsafe {
            RunWasmMemory64TestRunWasmTurbofanLoadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmMemory64TestRunWasmTurbofanLoadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// TODO(clemensb): Test atomic instructions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmLiftoffInitExpressionTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmMemory64TestRunWasmLiftoffInitExpressionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(clemensb): Test atomic instructions.

        run_wasm_init_expression(test_execution_tier::LIFTOFF);
    }
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_INIT_EXPRESSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_memory64_test_run_wasm_liftoff_init_expression_test_test_info() {
    *RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_INIT_EXPRESSION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmLiftoff_InitExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                63,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            UniquePtrRunWasmMemory64TestRunWasmLiftoffInitExpressionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmMemory64TestRunWasmLiftoffInitExpressionTest>,
                    UniquePtrRunWasmMemory64TestRunWasmLiftoffInitExpressionTest,
                >(TestFactoryImpl::<
                    RunWasmMemory64TestRunWasmLiftoffInitExpressionTest,
                >::new_run_wasm_memory64_test_run_wasm_liftoff_init_expression_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmTurbofanInitExpressionTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmMemory64TestRunWasmTurbofanInitExpressionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(clemensb): Test atomic instructions.

        run_wasm_init_expression(test_execution_tier::TURBOFAN);
    }
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_INIT_EXPRESSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_memory64_test_run_wasm_turbofan_init_expression_test_test_info() {
    *RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_INIT_EXPRESSION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RunWasmTurbofan_InitExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                63,
            ))
            .0,
            get_type_id_wasm_execution_test_base(),
            SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            UniquePtrRunWasmMemory64TestRunWasmTurbofanInitExpressionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<RunWasmMemory64TestRunWasmTurbofanInitExpressionTest>,
                    UniquePtrRunWasmMemory64TestRunWasmTurbofanInitExpressionTest,
                >(TestFactoryImpl::<
                    RunWasmMemory64TestRunWasmTurbofanInitExpressionTest,
                >::new_run_wasm_memory64_test_run_wasm_turbofan_init_expression_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub unsafe fn run_wasm_init_expression(execution_tier: TestExecutionTier) {
    let isolate = WasmExecutionTestBase::init_isolate_once();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(ErrorThrower, thrower = ErrorThrower::new(isolate, c"TestMemory64InitExpression".as_ptr()));
    //
    //
    //
    //
    //
    let data: [u8; 25] = [
        WASM_MAGIC as u8,
        (WASM_MAGIC >> 8) as u8,
        (WASM_MAGIC >> 16) as u8,
        (WASM_MAGIC >> 24) as u8,
        WASM_VERSION as u8,
        (WASM_VERSION >> 8) as u8,
        (WASM_VERSION >> 16) as u8,
        (WASM_VERSION >> 24) as u8,
        /* maximum size */ MEMORY_SECTION_CODE as u8,
        4,
        entry_count!(),
        /* type */ LimitsFlags::Memory64WithMaximum as u8,
        /* initial size */ 1,
        2,
        /* data bytes */ DATA_SECTION_CODE as u8,
        9,
        entry_count!(),
        /* linear memory index */ 0,
        EXPR_I64_CONST as u8,
        (255 & (1u8 << 7).wrapping_sub(1)) | 0x80,
        (((0xFFFFisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((0xFFFFisize >> 14) & ((1 << 7) - 1)) as u8,
        /* destination offset */ EXPR_END as u8,
        /* source size */ 1 & (1u8 << 7).wrapping_sub(1),
        b'c',
    ];
    compile_and_instantiate_for_testing(isolate, &raw mut thrower, vector_of_array_2::<u8, 25>(&raw const data));
    if ErrorThrower::error(&raw const thrower) {
        print(ErrorThrower::reify(&raw mut thrower).deref().base.base);
        fatal!(c"compile or instantiate error");
    }
}

impl RunWasmMemory64TestRunWasmLiftoffInitExpressionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_INIT_EXPRESSION_TEST_VTABLE);
        // TODO(clemensb): Test atomic instructions.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmMemory64TestRunWasmTurbofanInitExpressionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_INIT_EXPRESSION_TEST_VTABLE);
        // TODO(clemensb): Test atomic instructions.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmLiftoffInitExpressionTestVtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffInitExpressionTest),
    pub delete: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffInitExpressionTest),
    pub set_up: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffInitExpressionTest),
    pub tear_down: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffInitExpressionTest),
    pub test_body: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffInitExpressionTest),
    pub setup:
        unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffInitExpressionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_INIT_EXPRESSION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64TestRunWasmLiftoffInitExpressionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64TestRunWasmLiftoffInitExpressionTestVtable {
        destroy: RunWasmMemory64TestRunWasmLiftoffInitExpressionTest::destroy,
        delete: |p0| unsafe {
            RunWasmMemory64TestRunWasmLiftoffInitExpressionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmMemory64TestRunWasmLiftoffInitExpressionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmTurbofanInitExpressionTestVtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanInitExpressionTest),
    pub delete: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanInitExpressionTest),
    pub set_up: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanInitExpressionTest),
    pub tear_down: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanInitExpressionTest),
    pub test_body: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanInitExpressionTest),
    pub setup:
        unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanInitExpressionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_INIT_EXPRESSION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64TestRunWasmTurbofanInitExpressionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64TestRunWasmTurbofanInitExpressionTestVtable {
        destroy: RunWasmMemory64TestRunWasmTurbofanInitExpressionTest::destroy,
        delete: |p0| unsafe {
            RunWasmMemory64TestRunWasmTurbofanInitExpressionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmMemory64TestRunWasmTurbofanInitExpressionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmLiftoffMemorySizeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmMemory64TestRunWasmLiftoffMemorySizeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_memory_size(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_MEMORY_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_memory64_test_run_wasm_liftoff_memory_size_test_test_info() {
    *RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_MEMORY_SIZE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_MemorySize".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 92)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 92), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 92), UniquePtrRunWasmMemory64TestRunWasmLiftoffMemorySizeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmMemory64TestRunWasmLiftoffMemorySizeTest>, UniquePtrRunWasmMemory64TestRunWasmLiftoffMemorySizeTest>(TestFactoryImpl::<RunWasmMemory64TestRunWasmLiftoffMemorySizeTest>::new_run_wasm_memory64_test_run_wasm_liftoff_memory_size_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmTurbofanMemorySizeTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmMemory64TestRunWasmTurbofanMemorySizeTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_memory_size(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_MEMORY_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_memory64_test_run_wasm_turbofan_memory_size_test_test_info() {
    *RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_MEMORY_SIZE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_MemorySize".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 92)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 92), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 92), UniquePtrRunWasmMemory64TestRunWasmTurbofanMemorySizeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmMemory64TestRunWasmTurbofanMemorySizeTest>, UniquePtrRunWasmMemory64TestRunWasmTurbofanMemorySizeTest>(TestFactoryImpl::<RunWasmMemory64TestRunWasmTurbofanMemorySizeTest>::new_run_wasm_memory64_test_run_wasm_turbofan_memory_size_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_memory_size(execution_tier: TestExecutionTier) {
    rt::object!(r = Memory64RunnerUsize::construct(execution_tier));
    let num_pages: i32 = 13;
    Memory64RunnerUsize::add_memory_elems(r, (13 * WASM_PAGE_SIZE) as u32);
    WasmRunnerBase::build(r as *mut WasmRunnerBase, initializer_list::of(&[EXPR_MEMORY_SIZE as u8, 0]));
    let _cmp = cmp_eq_impl_i32_usize(num_pages, CommonWasmRunner0::<usize>::call(r as *mut CommonWasmRunner0<usize>));
    rt::check!(_cmp, v8_fatal, c"kNumPages == r.Call()");
}

impl RunWasmMemory64TestRunWasmLiftoffMemorySizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_MEMORY_SIZE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmMemory64TestRunWasmTurbofanMemorySizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_MEMORY_SIZE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmLiftoffMemorySizeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemorySizeTest),
    pub delete: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemorySizeTest),
    pub set_up: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemorySizeTest),
    pub tear_down: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemorySizeTest),
    pub test_body: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemorySizeTest),
    pub setup: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemorySizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_MEMORY_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64TestRunWasmLiftoffMemorySizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64TestRunWasmLiftoffMemorySizeTestVtable {
        destroy: RunWasmMemory64TestRunWasmLiftoffMemorySizeTest::destroy,
        delete: |p0| unsafe {
            RunWasmMemory64TestRunWasmLiftoffMemorySizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmMemory64TestRunWasmLiftoffMemorySizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmTurbofanMemorySizeTestVtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemorySizeTest),
    pub delete: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemorySizeTest),
    pub set_up: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemorySizeTest),
    pub tear_down: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemorySizeTest),
    pub test_body: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemorySizeTest),
    pub setup: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemorySizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_MEMORY_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64TestRunWasmTurbofanMemorySizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64TestRunWasmTurbofanMemorySizeTestVtable {
        destroy: RunWasmMemory64TestRunWasmTurbofanMemorySizeTest::destroy,
        delete: |p0| unsafe {
            RunWasmMemory64TestRunWasmTurbofanMemorySizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmMemory64TestRunWasmTurbofanMemorySizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_memory_grow(test_execution_tier::LIFTOFF); }
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_MEMORY_GROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_memory64_test_run_wasm_liftoff_memory_grow_test_test_info() {
    *RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_MEMORY_GROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmLiftoff_MemoryGrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 102)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 102), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 102), UniquePtrRunWasmMemory64TestRunWasmLiftoffMemoryGrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest>, UniquePtrRunWasmMemory64TestRunWasmLiftoffMemoryGrowTest>(TestFactoryImpl::<RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest>::new_run_wasm_memory64_test_run_wasm_liftoff_memory_grow_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest {
    pub base: WasmExecutionTestBase,
}

impl RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest {
    pub unsafe fn test_body(this: *mut Self) { run_wasm_memory_grow(test_execution_tier::TURBOFAN); }
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_MEMORY_GROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_run_wasm_memory64_test_run_wasm_turbofan_memory_grow_test_test_info() {
    *RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_MEMORY_GROW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunWasmTurbofan_MemoryGrow".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 102)).0, get_type_id_wasm_execution_test_base(), SuiteApiResolver::<WasmExecutionTestBase>::get_set_up_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 102), SuiteApiResolver::<WasmExecutionTestBase>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(), 102), UniquePtrRunWasmMemory64TestRunWasmTurbofanMemoryGrowTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest>, UniquePtrRunWasmMemory64TestRunWasmTurbofanMemoryGrowTest>(TestFactoryImpl::<RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest>::new_run_wasm_memory64_test_run_wasm_turbofan_memory_grow_test())).0) as *mut TestFactoryBase)
    };
}

pub unsafe fn run_wasm_memory_grow(execution_tier: TestExecutionTier) {
    rt::object!(r = Memory64Runner::<isize, isize>::construct(execution_tier));
    Memory64Runner::<isize, isize>::add_memory(r, WASM_PAGE_SIZE as u32, 13 * WASM_PAGE_SIZE, SharedFlag::new(false));
    WasmRunnerBase::build(
        r as *mut WasmRunnerBase,
        initializer_list::of(&[EXPR_LOCAL_GET as u8, 0, EXPR_MEMORY_GROW as u8, 0]),
    );
    let _cmp =
        cmp_eq_impl_isize_3(1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 6));
    rt::check!(_cmp, v8_fatal, c"1 == r.Call(6)");
    let _cmp =
        cmp_eq_impl_isize_3(7, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 1));
    rt::check!(_cmp, v8_fatal, c"7 == r.Call(1)");
    let _cmp =
        cmp_eq_impl_isize_3(-1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, -1));
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(-1)");
    let _cmp = cmp_eq_impl_isize_3(
        -1,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 1 << 31),
    );
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(int64_t{1} << 31)");
    let _cmp = cmp_eq_impl_isize_3(
        -1,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 1 << 32),
    );
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(int64_t{1} << 32)");
    let _cmp = cmp_eq_impl_isize_3(
        -1,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 1 << 33),
    );
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(int64_t{1} << 33)");
    let _cmp = cmp_eq_impl_isize_3(
        -1,
        CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 1 << 63),
    );
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(int64_t{1} << 63)");
    // Above the maximum of 13.
    let _cmp =
        cmp_eq_impl_isize_3(-1, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 6));
    rt::check!(_cmp, v8_fatal, c"-1 == r.Call(6)");
    // Just at the maximum of 13.
    let _cmp =
        cmp_eq_impl_isize_3(8, CommonWasmRunner::<isize, isize>::call(r as *mut CommonWasmRunner<isize, isize>, 5));
    rt::check!(_cmp, v8_fatal, c"8 == r.Call(5)");
}

impl RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_MEMORY_GROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

impl RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmExecutionTestBase::construct(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) = rt::table!(RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_MEMORY_GROW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmExecutionTestBase::destroy(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmLiftoffMemoryGrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest),
    pub delete: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest),
    pub set_up: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest),
    pub tear_down: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest),
    pub test_body: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest),
    pub setup: unsafe fn(*mut RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_LIFTOFF_MEMORY_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64TestRunWasmLiftoffMemoryGrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64TestRunWasmLiftoffMemoryGrowTestVtable {
        destroy: RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmMemory64TestRunWasmLiftoffMemoryGrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64TestRunWasmTurbofanMemoryGrowTestVtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest),
    pub delete: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest),
    pub set_up: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest),
    pub tear_down: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest),
    pub test_body: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest),
    pub setup: unsafe fn(*mut RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_WASM_MEMORY64_TEST_RUN_WASM_TURBOFAN_MEMORY_GROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64TestRunWasmTurbofanMemoryGrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64TestRunWasmTurbofanMemoryGrowTestVtable {
        destroy: RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest::destroy,
        delete: |p0| unsafe {
            RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunWasmMemory64TestRunWasmTurbofanMemoryGrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
