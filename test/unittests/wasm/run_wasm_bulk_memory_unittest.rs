// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-bulk-memory-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::string::string;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69;
use crate::src::copies::base::logging::{CmpEQImpl_i32_u32, CmpEQImpl_u32_u32, CmpEQImpl_u8_u8};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::initializer_list::{initializer_list_const_u8, initializer_list_u8};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Object, DirectHandle_WasmTableObject, HandleScope};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::Cast_WasmTableObject_Object_Tagged;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::wasm::value_type::kWasmFuncRef;
use crate::src::wasm::wasm_constants::kWasmPageSize;
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_objects::{WasmTableObject, WasmTrustedInstanceData};
use crate::src::wasm::wasm_opcodes::{
    kExprCallIndirect, kExprDataDrop, kExprI32Const, kExprLocalGet, kExprMemoryCopy, kExprMemoryFill, kExprMemoryInit,
    kExprTableCopy, kNumericPrefix,
};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::ToByte_ModuleTypeIndex;
use crate::test_::common::wasm::wasm_run_utils::{
    TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, test_execution_tier,
};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_i32_u8;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_590d_712_2590d, __Cr_make_unique_8581_712_18581, __Cr_make_unique_89e2_712_a89e2,
    __Cr_make_unique_d234_712_cd234, __Cr_make_unique_d9c6_712_ed9c6, __Cr_unique_ptr_1863_21863,
    __Cr_unique_ptr_3d2a_b3d2a, __Cr_unique_ptr_51f7_251f7, __Cr_unique_ptr_5d32_15d32, __Cr_unique_ptr_d519_7d519,
    __Cr_unique_ptr_d7e9_0d7e9, __Cr_unique_ptr_fda2_5fda2, __Cr_unique_ptr_ff1e_8ff1e, __Cr_unique_ptr_ff1e_9ff1e,
    make_unique_00fb, make_unique_0429, make_unique_0584, make_unique_07c9, make_unique_0fb0, make_unique_0fd1,
    make_unique_1313, make_unique_1694, make_unique_16de, make_unique_1f29, make_unique_2a50, make_unique_3459,
    make_unique_34cf, make_unique_3525, make_unique_4e88, make_unique_518f, make_unique_5288, make_unique_5647,
    make_unique_5672, make_unique_5966, make_unique_6330, make_unique_6486, make_unique_657e, make_unique_67c9,
    make_unique_7486, make_unique_74d9, make_unique_76dc, make_unique_7a1d, make_unique_7c5d, make_unique_7f83,
    make_unique_82eb, make_unique_82ef, make_unique_8893, make_unique_8b94, make_unique_8e35, make_unique_8f84,
    make_unique_9a00, make_unique_a06f, make_unique_a0a5, make_unique_a2f9, make_unique_a31f, make_unique_a850,
    make_unique_ad72, make_unique_b7ad, make_unique_ba77, make_unique_bc07, make_unique_be5f, make_unique_ca08,
    make_unique_d306, make_unique_d3b8, make_unique_d466, make_unique_daae, make_unique_dbcc, make_unique_dc64,
    make_unique_e240, make_unique_e440, make_unique_e60e, make_unique_e691, make_unique_e902, make_unique_f819,
    make_unique_f89b, unique_ptr_017f, unique_ptr_09f8, unique_ptr_0a49, unique_ptr_0a9a, unique_ptr_0c99,
    unique_ptr_0e98, unique_ptr_1083, unique_ptr_12ec, unique_ptr_1304, unique_ptr_1711, unique_ptr_1dfb,
    unique_ptr_23b9, unique_ptr_2bd5, unique_ptr_3923, unique_ptr_3ac6, unique_ptr_4272, unique_ptr_4502,
    unique_ptr_4560, unique_ptr_4585, unique_ptr_4b5f, unique_ptr_4e6b, unique_ptr_4ecc, unique_ptr_559c,
    unique_ptr_5942, unique_ptr_5dad, unique_ptr_5f5a, unique_ptr_6870, unique_ptr_6fae, unique_ptr_709c,
    unique_ptr_76b9, unique_ptr_8493, unique_ptr_9039, unique_ptr_9716, unique_ptr_9972, unique_ptr_9ca7,
    unique_ptr_a050, unique_ptr_a371, unique_ptr_a5f6, unique_ptr_a814, unique_ptr_adaf, unique_ptr_b705,
    unique_ptr_c038, unique_ptr_c175, unique_ptr_c192, unique_ptr_c1be, unique_ptr_c2d6, unique_ptr_c55a,
    unique_ptr_c7c3, unique_ptr_d0ff, unique_ptr_da41, unique_ptr_dfc8, unique_ptr_e102, unique_ptr_e4ac,
    unique_ptr_f583, unique_ptr_fb13, unique_ptr_fc12, unique_ptr_ff9f,
};
use crate::test_::unittests::copies::src::base::vector::{
    ArrayVector_const_u8_1, ArrayVector_const_u8_10, ArrayVector_const_u8_65536,
};
use crate::test_::unittests::copies::src::handles::handles::handle_WasmTableObject;
use crate::test_::unittests::copies::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_u32, CommonWasmRunner_u32_u32_u32_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner_u32, WasmRunner_u32_u32_u32_u32};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn CheckMemoryEquals(builder: *mut TestingModuleBuilder, index: usize, expected: *const vector_u8) {
    let mem_start = TestingModuleBuilder::raw_mem_start_u8(builder) as *const u8;
    let mem_end = TestingModuleBuilder::raw_mem_end_u8(builder) as *const u8;
    let mem_size = rt::ptr_diff(mem_end, mem_start) as usize;
    let _cmp = CmpLEImpl_usize_usize(index, mem_size);
    rt::check!(_cmp, V8_Fatal, c"index <= mem_size");
    let _cmp = CmpLEImpl_usize_usize(index.wrapping_add(vector_u8::size(expected)), mem_size);
    rt::check!(_cmp, V8_Fatal, c"index + expected.size() <= mem_size");
    for i in 0..vector_u8::size(expected) {
        let _cmp = CmpEQImpl_u8_u8(*vector_u8::op_index_const(expected, i), *mem_start.add(index.wrapping_add(i)));
        rt::check!(_cmp, V8_Fatal, c"expected[i] == mem_start[index + i]");
    }
}

pub unsafe fn CheckMemoryEqualsZero(builder: *mut TestingModuleBuilder, index: usize, length: usize) {
    let mem_start = TestingModuleBuilder::raw_mem_start_u8(builder) as *const u8;
    let mem_end = TestingModuleBuilder::raw_mem_end_u8(builder) as *const u8;
    let mem_size = rt::ptr_diff(mem_end, mem_start) as usize;
    let _cmp = CmpLEImpl_usize_usize(index, mem_size);
    rt::check!(_cmp, V8_Fatal, c"index <= mem_size");
    let _cmp = CmpLEImpl_usize_usize(index.wrapping_add(length), mem_size);
    rt::check!(_cmp, V8_Fatal, c"index + length <= mem_size");
    for i in 0..length {
        let _cmp = CmpEQImpl_i32_u8(0, *mem_start.add(index.wrapping_add(i)));
        rt::check!(_cmp, V8_Fatal, c"0 == mem_start[index + i]");
    }
}

pub unsafe fn CheckMemoryEqualsFollowedByZeroes(builder: *mut TestingModuleBuilder, expected: *const vector_u8) {
    CheckMemoryEquals(builder, 0, expected);
    CheckMemoryEqualsZero(
        builder,
        vector_u8::size(expected),
        (TestingModuleBuilder::mem_size(builder) as usize).wrapping_sub(vector_u8::size(expected)),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test),
    pub Setup:
        unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryInit(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ff1e_8ff1e);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryInit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                51,
            ),
            __Cr_unique_ptr_ff1e_8ff1e::release({
                *t_4.p() = make_unique_7486();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryInit(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d0ff);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryInit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_d0ff::release({
                *t_4.p() = make_unique_ba77();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryInit(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        ArrayVector_const_u8_10(RunWasm_MemoryInit_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryInit as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // All zeroes.
    CheckMemoryEqualsZero(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 0, kWasmPageSize);
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 10, 0, 10),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(10, 0, 10)");
    {
        let mut t_2 = rt::room!([u8; 20]);
        rt::temp!(t_1, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_1.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_2 = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
                        &raw const t_2
                    } as *const u8,
                    __size_: 20,
                },
            );
            t_1.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 5, 5),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, 5, 5)");
    {
        let mut t_4 = rt::room!([u8; 20]);
        rt::temp!(t_3, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_3.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_4 = [5, 6, 7, 8, 9, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
                        &raw const t_4
                    } as *const u8,
                    __size_: 20,
                },
            );
            t_3.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 10, 1, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(10, 1, 0)");
    {
        let mut t_6 = rt::room!([u8; 20]);
        rt::temp!(t_5, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_5.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_6 = [5, 6, 7, 8, 9, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
                        &raw const t_6
                    } as *const u8,
                    __size_: 20,
                },
            );
            t_5.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, kWasmPageSize as u32, 0, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(kWasmPageSize, 0, 0)");
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            size_of::<[u8; 10]>() as u32,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, sizeof(data), 0)");
}

pub static RunWasm_MemoryInit_data: rt::Const<[u8; 10]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryInitOutOfBoundsData(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a9a);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryInitOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_0a9a::release({
                *t_4.p() = make_unique_a06f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryInitOutOfBoundsData(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4502);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryInitOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_4502::release({
                *t_4.p() = make_unique_bc07();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryInitOutOfBoundsData(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        ArrayVector_const_u8_10(RunWasm_MemoryInitOutOfBoundsData_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryInit as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let last_5_bytes = (kWasmPageSize - 5) as u32;
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize - 5) as u32,
            0,
            6,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize - 5, 0, 6)");
    {
        let mut t_2 = rt::room!([u8; 5]);
        rt::temp!(t_1, vector_u8);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_u8::ctor_initializer_list_u8(
                t_1.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_2 = [0, 0, 0, 0, 0];
                        &raw const t_2
                    } as *const u8,
                    __size_: 5,
                },
            );
            t_1.live()
        });
    }
    TestingModuleBuilder::BlankMemory(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 5, 6),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 5, 6)");
    {
        let mut t_4 = rt::room!([u8; 5]);
        rt::temp!(t_3, vector_u8);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_u8::ctor_initializer_list_u8(
                t_3.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_4 = [0, 0, 0, 0, 0];
                        &raw const t_4
                    } as *const u8,
                    __size_: 5,
                },
            );
            t_3.live()
        });
    }
}

pub static RunWasm_MemoryInitOutOfBoundsData_data: rt::Const<[u8; 10]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryInitOutOfBounds(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b705);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryInitOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_b705::release({
                *t_4.p() = make_unique_67c9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryInitOutOfBounds(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff9f);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryInitOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_ff9f::release({
                *t_4.p() = make_unique_e902();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryInitOutOfBounds(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        ArrayVector_const_u8_65536(RunWasm_MemoryInitOutOfBounds_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryInit as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // OK, copy the full data segment to memory.
    CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 0, kWasmPageSize as u32);
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 1, kWasmPageSize as u32),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 1, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            1000,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 1000, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, kWasmPageSize as u32, 1),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, kWasmPageSize, 1)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, 0, kWasmPageSize as u32),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, 0, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1000,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1000, 0, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, kWasmPageSize as u32, 0, 1),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize, 0, 1)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize + 1) as u32,
            0,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize + 1, 0, 0)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            (kWasmPageSize + 1) as u32,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, kWasmPageSize + 1, 0)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, 1, 0xFFFFFFFF),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, 1, 0xFFFFFFFF)");
}

pub static RunWasm_MemoryInitOutOfBounds_data: rt::Const<[u8; 65536]> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test),
    pub Setup:
        unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryCopy(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bd5);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_2bd5::release({
                *t_4.p() = make_unique_d306();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryCopy(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76b9);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_76b9::release({
                *t_4.p() = make_unique_1694();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryCopy(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let mem = TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryCopy as u8,
                0,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    rt::memcpy_inline(
        mem as *mut rt::c_void,
        RunWasm_MemoryCopy_initial.p() as *const rt::c_void,
        size_of::<[u8; 8]>(),
    );
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 10, 1, 8),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(10, 1, 8)");
    {
        let mut t_2 = rt::room!([u8; 17]);
        rt::temp!(t_1, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_1.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_2 = [0, 11, 22, 33, 44, 55, 66, 77, 0, 0, 11, 22, 33, 44, 55, 66, 77];
                        &raw const t_2
                    } as *const u8,
                    __size_: 17,
                },
            );
            t_1.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 10, 2, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(10, 2, 0)");
    {
        let mut t_4 = rt::room!([u8; 17]);
        rt::temp!(t_3, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_3.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_4 = [0, 11, 22, 33, 44, 55, 66, 77, 0, 0, 11, 22, 33, 44, 55, 66, 77];
                        &raw const t_4
                    } as *const u8,
                    __size_: 17,
                },
            );
            t_3.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, kWasmPageSize as u32, 0, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(kWasmPageSize, 0, 0)");
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, kWasmPageSize as u32, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, kWasmPageSize, 0)");
}

pub static RunWasm_MemoryCopy_initial: rt::Const<[u8; 8]> = rt::Const::new([0, 11, 22, 33, 44, 55, 66, 77]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryCopyOverlapping(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f5a);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryCopyOverlapping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_5f5a::release({
                *t_4.p() = make_unique_e691();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryCopyOverlapping(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_23b9);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryCopyOverlapping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_23b9::release({
                *t_4.p() = make_unique_daae();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryCopyOverlapping(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let mem = TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryCopy as u8,
                0,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    rt::memcpy_inline(
        mem as *mut rt::c_void,
        RunWasm_MemoryCopyOverlapping_initial.p() as *const rt::c_void,
        size_of::<[u8; 3]>(),
    );
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 2, 0, 3),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(2, 0, 3)");
    {
        let mut t_2 = rt::room!([u8; 5]);
        rt::temp!(t_1, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_1.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_2 = [10, 20, 10, 20, 30];
                        &raw const t_2
                    } as *const u8,
                    __size_: 5,
                },
            );
            t_1.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 2, 3),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, 2, 3)");
    {
        let mut t_4 = rt::room!([u8; 5]);
        rt::temp!(t_3, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_3.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_4 = [10, 20, 30, 20, 30];
                        &raw const t_4
                    } as *const u8,
                    __size_: 5,
                },
            );
            t_3.live()
        });
    }
}

pub static RunWasm_MemoryCopyOverlapping_initial: rt::Const<[u8; 3]> = rt::Const::new([10, 20, 30]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryCopyOutOfBoundsData(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9716);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryCopyOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                184,
            ),
            unique_ptr_9716::release({
                *t_4.p() = make_unique_be5f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryCopyOutOfBoundsData(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ff1e_9ff1e);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryCopyOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                184,
            ),
            __Cr_unique_ptr_ff1e_9ff1e::release({
                *t_4.p() = make_unique_e60e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryCopyOutOfBoundsData(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let mem = TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryCopy as u8,
                0,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    rt::memcpy_inline(
        mem as *mut rt::c_void,
        RunWasm_MemoryCopyOutOfBoundsData_data.p() as *const rt::c_void,
        size_of::<[u8; 8]>(),
    );
    let last_5_bytes = (kWasmPageSize - 5) as u32;
    {
        let mut t_2 = rt::room!([u8; 5]);
        rt::temp!(t_1, vector_u8);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_u8::ctor_initializer_list_u8(
                t_1.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_2 = [0, 0, 0, 0, 0];
                        &raw const t_2
                    } as *const u8,
                    __size_: 5,
                },
            );
            t_1.live()
        });
    }
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, last_5_bytes, 0, 6),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(last_5_bytes, 0, 6)");
    {
        let mut t_4 = rt::room!([u8; 5]);
        rt::temp!(t_3, vector_u8);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_u8::ctor_initializer_list_u8(
                t_3.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_4 = [0, 0, 0, 0, 0];
                        &raw const t_4
                    } as *const u8,
                    __size_: 5,
                },
            );
            t_3.live()
        });
    }
    TestingModuleBuilder::BlankMemory(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    rt::memcpy_inline(
        mem.offset(last_5_bytes as isize) as *mut rt::c_void,
        RunWasm_MemoryCopyOutOfBoundsData_data.p() as *const rt::c_void,
        5usize,
    );
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            last_5_bytes,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, last_5_bytes, kWasmPageSize)");
    {
        let mut t_6 = rt::room!([u8; 5]);
        rt::temp!(t_5, vector_u8);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_u8::ctor_initializer_list_u8(
                t_5.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_6 = [11, 22, 33, 44, 55];
                        &raw const t_6
                    } as *const u8,
                    __size_: 5,
                },
            );
            t_5.live()
        });
    }
    TestingModuleBuilder::BlankMemory(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    rt::memcpy_inline(
        mem.offset(last_5_bytes as isize) as *mut rt::c_void,
        RunWasm_MemoryCopyOutOfBoundsData_data.p() as *const rt::c_void,
        5usize,
    );
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            last_5_bytes,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(last_5_bytes, 0, kWasmPageSize)");
    {
        let mut t_8 = rt::room!([u8; 5]);
        rt::temp!(t_7, vector_u8);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_u8::ctor_initializer_list_u8(
                t_7.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_8 = [11, 22, 33, 44, 55];
                        &raw const t_8
                    } as *const u8,
                    __size_: 5,
                },
            );
            t_7.live()
        });
    }
}

pub static RunWasm_MemoryCopyOutOfBoundsData_data: rt::Const<[u8; 8]> =
    rt::Const::new([11, 22, 33, 44, 55, 66, 77, 88]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryCopyOutOfBounds(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da41);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryCopyOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_da41::release({
                *t_4.p() = make_unique_5288();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryCopyOutOfBounds(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9972);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryCopyOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_9972::release({
                *t_4.p() = make_unique_16de();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryCopyOutOfBounds(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryCopy as u8,
                0,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 0, kWasmPageSize as u32),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, 0, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 1, kWasmPageSize as u32),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 1, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            1000,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 1000, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, kWasmPageSize as u32, 1),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, kWasmPageSize, 1)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, 0, kWasmPageSize as u32),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, 0, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1000,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1000, 0, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, kWasmPageSize as u32, 0, 1),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize, 0, 1)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize + 1) as u32,
            0,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize + 1, 0, 0)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            (kWasmPageSize + 1) as u32,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, kWasmPageSize + 1, 0)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, 1, 0xFFFFFFFF),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, 1, 0xFFFFFFFF)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test),
    pub Setup:
        unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryFill(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9039);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryFill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_9039::release({
                *t_4.p() = make_unique_8f84();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryFill(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c038);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryFill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_c038::release({
                *t_4.p() = make_unique_7c5d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryFill(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryFill as u8,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, 33, 5),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(1, 33, 5)");
    {
        let mut t_2 = rt::room!([u8; 6]);
        rt::temp!(t_1, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_1.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_2 = [0, 33, 33, 33, 33, 33];
                        &raw const t_2
                    } as *const u8,
                    __size_: 6,
                },
            );
            t_1.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 4, 66, 4),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(4, 66, 4)");
    {
        let mut t_4 = rt::room!([u8; 8]);
        rt::temp!(t_3, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_3.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_4 = [0, 33, 33, 33, 66, 66, 66, 66];
                        &raw const t_4
                    } as *const u8,
                    __size_: 8,
                },
            );
            t_3.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 4, 66, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(4, 66, 0)");
    {
        let mut t_6 = rt::room!([u8; 8]);
        rt::temp!(t_5, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_5.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_6 = [0, 33, 33, 33, 66, 66, 66, 66];
                        &raw const t_6
                    } as *const u8,
                    __size_: 8,
                },
            );
            t_5.live()
        });
    }
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, kWasmPageSize as u32, 66, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(kWasmPageSize, 66, 0)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryFillValueWrapsToByte(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d7e9_0d7e9);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryFillValueWrapsToByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                261,
            ),
            __Cr_unique_ptr_d7e9_0d7e9::release({
                *t_4.p() = make_unique_6486();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryFillValueWrapsToByte(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e98);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryFillValueWrapsToByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                261,
            ),
            unique_ptr_0e98::release({
                *t_4.p() = make_unique_7a1d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryFillValueWrapsToByte(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryFill as u8,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let _cmp = CmpEQImpl_i32_u32(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 1000, 3),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, 1000, 3)");
    let expected: u8 = 232 & 255;
    {
        let mut t_2 = rt::room!([u8; 3]);
        rt::temp!(t_1, vector_u8);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_u8::ctor_initializer_list_u8(
                t_1.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_2 = [expected, expected, expected];
                        &raw const t_2
                    } as *const u8,
                    __size_: 3,
                },
            );
            t_1.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryFillOutOfBoundsData(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dfb);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryFillOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                273,
            ),
            unique_ptr_1dfb::release({
                *t_4.p() = make_unique_4e88();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryFillOutOfBoundsData(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc12);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryFillOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                273,
            ),
            unique_ptr_fc12::release({
                *t_4.p() = make_unique_a31f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryFillOutOfBoundsData(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryFill as u8,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let v: u8 = 123;
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize - 5) as u32,
            v as u32,
            999,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize - 5, v, 999)");
    {
        let mut t_2 = rt::room!([u8; 6]);
        rt::temp!(t_1, vector_u8);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmPageSize - 6, {
            vector_u8::ctor_initializer_list_u8(
                t_1.p(),
                initializer_list_u8 {
                    __begin_: {
                        t_2 = [0, 0, 0, 0, 0, 0];
                        &raw const t_2
                    } as *const u8,
                    __size_: 6,
                },
            );
            t_1.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryFillOutOfBounds(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c99);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryFillOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_0c99::release({
                *t_4.p() = make_unique_00fb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryFillOutOfBounds(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6fae);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryFillOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_6fae::release({
                *t_4.p() = make_unique_f89b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryFillOutOfBounds(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryFill as u8,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 11] as *const u8,
            __size_: 11,
        },
    );
    let v: u8 = 123;
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1,
            v as u32,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, v, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1000,
            v as u32,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1000, v, kWasmPageSize)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            kWasmPageSize as u32,
            v as u32,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize, v, 1)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize + 1) as u32,
            v as u32,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize + 1, v, 0)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, v as u32, 0xFFFFFFFF),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, v, 0xFFFFFFFF)");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_DataDropTwice(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4585);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_DataDropTwice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    305,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                305,
            ),
            unique_ptr_4585::release({
                *t_4.p() = __Cr_make_unique_d234_712_cd234();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_DataDropTwice(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e6b);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_DataDropTwice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    305,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                305,
            ),
            unique_ptr_4e6b::release({
                *t_4.p() = make_unique_8b94();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_DataDropTwice(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32);
    WasmRunner_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        ArrayVector_const_u8_1(RunWasm_DataDropTwice_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kNumericPrefix as u8,
                kExprDataDrop as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let _cmp = CmpEQImpl_i32_u32(0, CommonWasmRunner_u32::Call(r as *mut CommonWasmRunner_u32));
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call()");
    let _cmp = CmpEQImpl_i32_u32(0, CommonWasmRunner_u32::Call(r as *mut CommonWasmRunner_u32));
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call()");
}

pub static RunWasm_DataDropTwice_data: rt::Const<[u8; 1]> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_DataDropThenMemoryInit(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6870);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_DataDropThenMemoryInit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_6870::release({
                *t_4.p() = make_unique_d466();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_DataDropThenMemoryInit(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3923);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_DataDropThenMemoryInit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_3923::release({
                *t_4.p() = make_unique_a0a5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_DataDropThenMemoryInit(execution_tier: TestExecutionTier) {
    rt::local!(r, WasmRunner_u32);
    WasmRunner_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        SharedFlag::base_new_bool_ref_758fd(false),
        address_type::kI32,
        optional_usize::new(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        ArrayVector_const_u8_10(RunWasm_DataDropThenMemoryInit_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kNumericPrefix as u8,
                kExprDataDrop as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (1i32 & ((1 << 7) - 1)) as u8,
                kExprI32Const as u8,
                (2i32 & ((1 << 7) - 1)) as u8,
                kNumericPrefix as u8,
                kExprMemoryInit as u8,
                (0i32 & ((1 << 7) - 1)) as u8,
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 15] as *const u8,
            __size_: 15,
        },
    );
    let _cmp = CmpEQImpl_u32_u32(0xDEADBEEF, CommonWasmRunner_u32::Call(r as *mut CommonWasmRunner_u32));
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call()");
}

pub static RunWasm_DataDropThenMemoryInit_data: rt::Const<[u8; 10]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

pub unsafe fn TestTableCopyInbounds(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let kTableSize: u32 = 5;
    // Add 10 function tables, even though we only test one table.
    for _ in 0..10i32 {
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            std::ptr::null::<u16>(),
            kTableSize,
            kWasmFuncRef.base.to_ValueType(),
        );
    }
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprTableCopy as u8,
                table_dst as u8,
                table_src as u8,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let mut i: u32 = 0;
    while i <= kTableSize {
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, i);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0.0,
            0,
            i,
            kTableSize.wrapping_sub(i),
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0.0,
            i,
            0,
            kTableSize.wrapping_sub(i),
        );
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyInboundsFrom0To0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1863_21863);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyInboundsFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                347,
            ),
            __Cr_unique_ptr_1863_21863::release({
                *t_4.p() = make_unique_0fb0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyInboundsFrom0To0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e4ac);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyInboundsFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_e4ac::release({
                *t_4.p() = make_unique_82ef();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyInboundsFrom0To0(execution_tier: TestExecutionTier) {
    TestTableCopyInbounds(execution_tier, 0, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyInboundsFrom3To0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12ec);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyInboundsFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    351,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                351,
            ),
            unique_ptr_12ec::release({
                *t_4.p() = make_unique_3459();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyInboundsFrom3To0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ecc);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyInboundsFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    351,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                351,
            ),
            unique_ptr_4ecc::release({
                *t_4.p() = make_unique_b7ad();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyInboundsFrom3To0(execution_tier: TestExecutionTier) {
    TestTableCopyInbounds(execution_tier, 3, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyInboundsFrom5To9(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a814);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyInboundsFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                355,
            ),
            unique_ptr_a814::release({
                *t_4.p() = make_unique_0584();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyInboundsFrom5To9(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb13);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyInboundsFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                355,
            ),
            unique_ptr_fb13::release({
                *t_4.p() = make_unique_dbcc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyInboundsFrom5To9(execution_tier: TestExecutionTier) {
    TestTableCopyInbounds(execution_tier, 5, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyInboundsFrom6To6(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c2d6);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyInboundsFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    359,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                359,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                359,
            ),
            unique_ptr_c2d6::release({
                *t_4.p() = make_unique_0429();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyInboundsFrom6To6(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b5f);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyInboundsFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    359,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                359,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                359,
            ),
            unique_ptr_4b5f::release({
                *t_4.p() = make_unique_f819();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyInboundsFrom6To6(execution_tier: TestExecutionTier) {
    TestTableCopyInbounds(execution_tier, 6, 6);
}

pub unsafe fn CheckTable_5150(
    isolate: *mut Isolate,
    table: DirectHandle_WasmTableObject,
    args: DirectHandle_Object,
    args_4: DirectHandle_Object,
    args_5: DirectHandle_Object,
    args_6: DirectHandle_Object,
    args_7: DirectHandle_Object,
) {
    let args_length: u32 = 5;
    let _cmp = CmpEQImpl_i32_u32(WasmTableObject::current_length(table.op_arrow().op_arrow().op_arrow()), args_length);
    rt::check!(_cmp, V8_Fatal, c"table->current_length() == args_length");
    let mut handles: [DirectHandle_Object; 5] = [args, args_4, args_5, args_6, args_7];
    for i in 0..args_length {
        rt::check!(
            WasmTableObject::Get(isolate, table, i).is_identical_to_Object_DirectHandle_Object(
                *(&raw mut handles as *mut DirectHandle_Object).offset(i as isize)
            ),
            V8_Fatal,
            c"WasmTableObject::Get(isolate, table, i).is_identical_to(handles[i])"
        );
    }
}

pub unsafe fn CheckTableCall_2a35(
    isolate: *mut Isolate,
    table: DirectHandle_WasmTableObject,
    r: *mut WasmRunner_u32_u32_u32_u32,
    function_index: u32,
    args: f64,
    args_6: f64,
    args_7: f64,
    args_8: f64,
    args_9: f64,
) {
    let args_length: u32 = 5;
    let _cmp = CmpEQImpl_i32_u32(WasmTableObject::current_length(table.op_arrow().op_arrow().op_arrow()), args_length);
    rt::check!(_cmp, V8_Fatal, c"table->current_length() == args_length");
    let mut expected: [f64; 5] = [args, args_6, args_7, args_8, args_9];
    for i in 0..args_length {
        let mut buffer: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            i as f64,
        ))];
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            *(&raw mut expected as *mut f64).offset(i as isize),
            function_index,
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut buffer)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
    }
}

pub unsafe fn TestTableCopyElems(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let kTableSize: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index =
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::i_v());
    for i in 0..kTableSize {
        let fn_: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_v(), c"f".as_ptr());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            fn_,
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (i as i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmFunctionCompiler::SetSigIndex(fn_, sig_index);
        *(function_indexes as *mut u16).offset(i as isize) = WasmFunctionCompiler::function_index(fn_) as u16;
    }
    for _ in 0..10i32 {
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            function_indexes as *const u16,
            kTableSize,
            kWasmFuncRef.base.to_ValueType(),
        );
    }
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprTableCopy as u8,
                table_dst as u8,
                table_src as u8,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    TestingModuleBuilder::InitializeWrapperCache(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    let table = handle_WasmTableObject(
        Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::tables(
                    TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                table_dst as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, kTableSize);
    let f0 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 0);
    let f1 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 1);
    let f2 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 2);
    let f3 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 3);
    let f4 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 4);
    if table_dst == table_src {
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f0, f1, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 1);
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f1, f1, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 2);
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f1, f2, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 3, 0, 2);
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f1, f2, f2, f1, f2);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 1, 0, 2);
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f1, f1, f2, f1, f2);
    } else {
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f0, f1, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 1);
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f1, f1, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 2);
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f1, f2, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 3, 0, 2);
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f1, f2, f2, f0, f1);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 1, 0, 2);
        CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f1, f0, f1, f0, f1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyElemsFrom0To0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fda2_5fda2);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyElemsFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                449,
            ),
            __Cr_unique_ptr_fda2_5fda2::release({
                *t_4.p() = make_unique_76dc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyElemsFrom0To0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_709c);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyElemsFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                449,
            ),
            unique_ptr_709c::release({
                *t_4.p() = make_unique_a2f9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyElemsFrom0To0(execution_tier: TestExecutionTier) {
    TestTableCopyElems(execution_tier, 0, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyElemsFrom3To0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ac6);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyElemsFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                453,
            ),
            unique_ptr_3ac6::release({
                *t_4.p() = make_unique_dc64();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyElemsFrom3To0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_51f7_251f7);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyElemsFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                453,
            ),
            __Cr_unique_ptr_51f7_251f7::release({
                *t_4.p() = make_unique_ca08();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyElemsFrom3To0(execution_tier: TestExecutionTier) {
    TestTableCopyElems(execution_tier, 3, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyElemsFrom5To9(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c7c3);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyElemsFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                457,
            ),
            unique_ptr_c7c3::release({
                *t_4.p() = make_unique_657e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyElemsFrom5To9(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c55a);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyElemsFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                457,
            ),
            unique_ptr_c55a::release({
                *t_4.p() = make_unique_e240();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyElemsFrom5To9(execution_tier: TestExecutionTier) {
    TestTableCopyElems(execution_tier, 5, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyElemsFrom6To6(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1be);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyElemsFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    461,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                461,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                461,
            ),
            unique_ptr_c1be::release({
                *t_4.p() = make_unique_518f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyElemsFrom6To6(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_adaf);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyElemsFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    461,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                461,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                461,
            ),
            unique_ptr_adaf::release({
                *t_4.p() = make_unique_34cf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyElemsFrom6To6(execution_tier: TestExecutionTier) {
    TestTableCopyElems(execution_tier, 6, 6);
}

pub unsafe fn TestTableCopyCalls(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let kTableSize: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index =
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::i_v());
    for i in 0..kTableSize {
        let fn_: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_v(), c"f".as_ptr());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            fn_,
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (i as i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmFunctionCompiler::SetSigIndex(fn_, sig_index);
        *(function_indexes as *mut u16).offset(i as isize) = WasmFunctionCompiler::function_index(fn_) as u16;
    }
    for _ in 0..10i32 {
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            function_indexes as *const u16,
            kTableSize,
            kWasmFuncRef.base.to_ValueType(),
        );
    }
    let call: *mut WasmFunctionCompiler =
        WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_i(), c"call".as_ptr());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        call,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprCallIndirect as u8,
                ToByte_ModuleTypeIndex(sig_index),
                table_dst as u8,
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let call_index = WasmFunctionCompiler::function_index(call);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprTableCopy as u8,
                table_dst as u8,
                table_src as u8,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let table = handle_WasmTableObject(
        Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::tables(
                    TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                table_dst as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if table_dst == table_src {
        CheckTableCall_2a35(
            isolate,
            DirectHandle_WasmTableObject::new_WasmTableObject(table),
            r,
            call_index,
            0.0,
            1.0,
            2.0,
            3.0,
            4.0,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 1);
        CheckTableCall_2a35(
            isolate,
            DirectHandle_WasmTableObject::new_WasmTableObject(table),
            r,
            call_index,
            1.0,
            1.0,
            2.0,
            3.0,
            4.0,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 2);
        CheckTableCall_2a35(
            isolate,
            DirectHandle_WasmTableObject::new_WasmTableObject(table),
            r,
            call_index,
            1.0,
            2.0,
            2.0,
            3.0,
            4.0,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 3, 0, 2);
        CheckTableCall_2a35(
            isolate,
            DirectHandle_WasmTableObject::new_WasmTableObject(table),
            r,
            call_index,
            1.0,
            2.0,
            2.0,
            1.0,
            2.0,
        );
    } else {
        CheckTableCall_2a35(
            isolate,
            DirectHandle_WasmTableObject::new_WasmTableObject(table),
            r,
            call_index,
            0.0,
            1.0,
            2.0,
            3.0,
            4.0,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 1);
        CheckTableCall_2a35(
            isolate,
            DirectHandle_WasmTableObject::new_WasmTableObject(table),
            r,
            call_index,
            1.0,
            1.0,
            2.0,
            3.0,
            4.0,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 2);
        CheckTableCall_2a35(
            isolate,
            DirectHandle_WasmTableObject::new_WasmTableObject(table),
            r,
            call_index,
            1.0,
            2.0,
            2.0,
            3.0,
            4.0,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 3, 0, 2);
        CheckTableCall_2a35(
            isolate,
            DirectHandle_WasmTableObject::new_WasmTableObject(table),
            r,
            call_index,
            1.0,
            2.0,
            2.0,
            0.0,
            1.0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyCallsTo0From0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09f8);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyCallsTo0From0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    519,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                519,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                519,
            ),
            unique_ptr_09f8::release({
                *t_4.p() = make_unique_2a50();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyCallsTo0From0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a49);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyCallsTo0From0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    519,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                519,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                519,
            ),
            unique_ptr_0a49::release({
                *t_4.p() = __Cr_make_unique_590d_712_2590d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyCallsTo0From0(execution_tier: TestExecutionTier) {
    TestTableCopyCalls(execution_tier, 0, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyCallsTo3From0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c175);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyCallsTo3From0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_c175::release({
                *t_4.p() = make_unique_6330();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyCallsTo3From0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f583);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyCallsTo3From0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_f583::release({
                *t_4.p() = __Cr_make_unique_89e2_712_a89e2();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyCallsTo3From0(execution_tier: TestExecutionTier) {
    TestTableCopyCalls(execution_tier, 3, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyCallsTo5From9(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_017f);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyCallsTo5From9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    527,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                527,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                527,
            ),
            unique_ptr_017f::release({
                *t_4.p() = make_unique_d3b8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyCallsTo5From9(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5942);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyCallsTo5From9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    527,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                527,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                527,
            ),
            unique_ptr_5942::release({
                *t_4.p() = make_unique_5672();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyCallsTo5From9(execution_tier: TestExecutionTier) {
    TestTableCopyCalls(execution_tier, 5, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyCallsTo6From6(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ca7);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyCallsTo6From6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                531,
            ),
            unique_ptr_9ca7::release({
                *t_4.p() = make_unique_1313();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyCallsTo6From6(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d519_7d519);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyCallsTo6From6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                531,
            ),
            __Cr_unique_ptr_d519_7d519::release({
                *t_4.p() = make_unique_74d9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyCallsTo6From6(execution_tier: TestExecutionTier) {
    TestTableCopyCalls(execution_tier, 6, 6);
}

pub unsafe fn TestTableCopyOobWrites(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let kTableSize: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index =
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::i_v());
    for i in 0..kTableSize {
        let fn_: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_v(), c"f".as_ptr());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            fn_,
            initializer_list_const_u8 {
                __begin_: &[kExprI32Const as u8, (i as i32 & ((1 << 7) - 1)) as u8] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
        );
        WasmFunctionCompiler::SetSigIndex(fn_, sig_index);
        *(function_indexes as *mut u16).offset(i as isize) = WasmFunctionCompiler::function_index(fn_) as u16;
    }
    for _ in 0..10i32 {
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            function_indexes as *const u16,
            kTableSize,
            kWasmFuncRef.base.to_ValueType(),
        );
    }
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprTableCopy as u8,
                table_dst as u8,
                table_src as u8,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    TestingModuleBuilder::InitializeWrapperCache(WasmRunnerBase::builder(r as *mut WasmRunnerBase));
    let table = handle_WasmTableObject(
        Cast_WasmTableObject_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                WasmTrustedInstanceData::tables(
                    TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                table_dst as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // Fill the dst table with values from the src table, to make checks easier.
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, kTableSize);
    let f0 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 0);
    let f1 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 1);
    let f2 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 2);
    let f3 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 3);
    let f4 = WasmTableObject::Get(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), 4);
    CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f0, f1, f2, f3, f4);
    // Failing table.copy should not have any effect.
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 3735928559.0, 3, 0, 3);
    CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f0, f1, f2, f3, f4);
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 3735928559.0, 0, 4, 2);
    CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f0, f1, f2, f3, f4);
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        3,
        0,
        99,
    );
    CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f0, f1, f2, f3, f4);
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        0,
        1,
        99,
    );
    CheckTable_5150(isolate, DirectHandle_WasmTableObject::new_WasmTableObject(table), f0, f1, f2, f3, f4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOobWritesFrom0To0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e102);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOobWritesFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    590,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                590,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                590,
            ),
            unique_ptr_e102::release({
                *t_4.p() = make_unique_3525();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOobWritesFrom0To0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1711);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOobWritesFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    590,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                590,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                590,
            ),
            unique_ptr_1711::release({
                *t_4.p() = make_unique_e440();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyOobWritesFrom0To0(execution_tier: TestExecutionTier) {
    TestTableCopyOobWrites(execution_tier, 0, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOobWritesFrom3To0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4560);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOobWritesFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                594,
            ),
            unique_ptr_4560::release({
                *t_4.p() = make_unique_5647();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOobWritesFrom3To0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfc8);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOobWritesFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                594,
            ),
            unique_ptr_dfc8::release({
                *t_4.p() = __Cr_make_unique_d9c6_712_ed9c6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyOobWritesFrom3To0(execution_tier: TestExecutionTier) {
    TestTableCopyOobWrites(execution_tier, 3, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOobWritesFrom5To9(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a050);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOobWritesFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_a050::release({
                *t_4.p() = make_unique_8893();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOobWritesFrom5To9(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3d2a_b3d2a);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOobWritesFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                598,
            ),
            __Cr_unique_ptr_3d2a_b3d2a::release({
                *t_4.p() = make_unique_9a00();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyOobWritesFrom5To9(execution_tier: TestExecutionTier) {
    TestTableCopyOobWrites(execution_tier, 5, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOobWritesFrom6To6(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8493);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOobWritesFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    602,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                602,
            ),
            unique_ptr_8493::release({
                *t_4.p() = make_unique_5966();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOobWritesFrom6To6(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1304);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOobWritesFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    602,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                602,
            ),
            unique_ptr_1304::release({
                *t_4.p() = make_unique_ad72();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyOobWritesFrom6To6(execution_tier: TestExecutionTier) {
    TestTableCopyOobWrites(execution_tier, 6, 6);
}

pub unsafe fn TestTableCopyOob1(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let kTableSize: u32 = 5;
    for _ in 0..10i32 {
        TestingModuleBuilder::AddIndirectFunctionTable(
            WasmRunnerBase::builder(r as *mut WasmRunnerBase),
            std::ptr::null::<u16>(),
            kTableSize,
            kWasmFuncRef.base.to_ValueType(),
        );
    }
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprTableCopy as u8,
                table_dst as u8,
                table_src as u8,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, 1);
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, kTableSize);
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        0,
        0,
        kTableSize.wrapping_add(1),
    );
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        1,
        0,
        kTableSize,
    );
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        0,
        1,
        kTableSize,
    );
    let mut big: u32 = 1000000;
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        big,
        0,
        0,
    );
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        0,
        big,
        0,
    );
    let mut big: u32 = u32::MAX;
    while big > 1000 {
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            3735928559.0,
            big,
            0,
            1,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            3735928559.0,
            0,
            big,
            1,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            3735928559.0,
            0,
            0,
            big,
        );
        big >>= 1;
    }
    let mut big: u32 = 0xfffffc18;
    while big != 0 {
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            3735928559.0,
            big,
            0,
            1,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            3735928559.0,
            0,
            big,
            1,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            3735928559.0,
            0,
            0,
            big,
        );
        big <<= 1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOob1From0To0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5d32_15d32);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOob1From0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    644,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                644,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                644,
            ),
            __Cr_unique_ptr_5d32_15d32::release({
                *t_4.p() = make_unique_0fd1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOob1From0To0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a371);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOob1From0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    644,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                644,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                644,
            ),
            unique_ptr_a371::release({
                *t_4.p() = make_unique_a850();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyOob1From0To0(execution_tier: TestExecutionTier) {
    TestTableCopyOob1(execution_tier, 0, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOob1From3To0(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5dad);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOob1From3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    648,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                648,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                648,
            ),
            unique_ptr_5dad::release({
                *t_4.p() = make_unique_82eb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOob1From3To0(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a5f6);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOob1From3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    648,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                648,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                648,
            ),
            unique_ptr_a5f6::release({
                *t_4.p() = make_unique_1f29();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyOob1From3To0(execution_tier: TestExecutionTier) {
    TestTableCopyOob1(execution_tier, 3, 0);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOob1From5To9(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1083);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOob1From5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                652,
            ),
            unique_ptr_1083::release({
                *t_4.p() = make_unique_7f83();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOob1From5To9(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4272);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOob1From5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                652,
            ),
            unique_ptr_4272::release({
                *t_4.p() = __Cr_make_unique_8581_712_18581();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyOob1From5To9(execution_tier: TestExecutionTier) {
    TestTableCopyOob1(execution_tier, 5, 9);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOob1From6To6(test_execution_tier::kLiftoff); }
}

pub static RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c192);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOob1From6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    656,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                656,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                656,
            ),
            unique_ptr_c192::release({
                *t_4.p() = make_unique_8e35();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test),
    pub delete: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test),
    pub SetUp: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test),
    pub TearDown: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test),
    pub TestBody: unsafe fn(*mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test),
    pub Setup: unsafe fn(
        *mut RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test_vtable {
        destroy: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test::dtor,
        delete: |p0| unsafe {
            RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_TableCopyOob1From6To6(test_execution_tier::kTurbofan); }
}

pub static RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test_test_info_() {
    *RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_559c);
        string::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOob1From6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    656,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                656,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                656,
            ),
            unique_ptr_559c::release({
                *t_4.p() = make_unique_07c9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_TableCopyOob1From6To6(execution_tier: TestExecutionTier) {
    TestTableCopyOob1(execution_tier, 6, 6);
}
