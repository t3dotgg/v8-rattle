// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-bulk-memory-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_017f_b017f, __Cr_unique_ptr_1863_21863, __Cr_unique_ptr_3d2a_b3d2a, __Cr_unique_ptr_51f7_251f7,
    __Cr_unique_ptr_5d32_15d32, __Cr_unique_ptr_d519_7d519, __Cr_unique_ptr_d7e9_0d7e9, __Cr_unique_ptr_fda2_5fda2,
    __Cr_unique_ptr_ff1e_8ff1e, __Cr_unique_ptr_ff1e_9ff1e, make_unique_T_712, unique_ptr_09f8, unique_ptr_0a49,
    unique_ptr_0a9a, unique_ptr_0c99, unique_ptr_0e98, unique_ptr_1083, unique_ptr_12ec, unique_ptr_1304,
    unique_ptr_1711, unique_ptr_1dfb, unique_ptr_23b9, unique_ptr_2bd5, unique_ptr_3923, unique_ptr_3ac6,
    unique_ptr_4272, unique_ptr_4502, unique_ptr_4560, unique_ptr_4585, unique_ptr_4b5f, unique_ptr_4e6b,
    unique_ptr_4ecc, unique_ptr_559c, unique_ptr_5942, unique_ptr_5dad, unique_ptr_5f5a, unique_ptr_6870,
    unique_ptr_6fae, unique_ptr_709c, unique_ptr_76b9, unique_ptr_8493, unique_ptr_9039, unique_ptr_9716,
    unique_ptr_9972, unique_ptr_9ca7, unique_ptr_a050, unique_ptr_a371, unique_ptr_a5f6, unique_ptr_a814,
    unique_ptr_adaf, unique_ptr_b705, unique_ptr_c038, unique_ptr_c175, unique_ptr_c192, unique_ptr_c1be,
    unique_ptr_c2d6, unique_ptr_c55a, unique_ptr_c7c3, unique_ptr_d0ff, unique_ptr_da41, unique_ptr_dfc8,
    unique_ptr_e102, unique_ptr_e4ac, unique_ptr_f583, unique_ptr_fb13, unique_ptr_fc12, unique_ptr_ff9f,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    CmpLEImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_88ed3,
    base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_ArrayVector_T_243_66e3b, base_VectorOf_T_256_260ef};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::internal_Union_e13b5;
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
    CommonWasmRunner_u32_u32_u32_u32, TestExecutionTier, TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase,
    test_execution_tier, wasm_CommonWasmRunner_43501,
};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_i32_u8;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, WasmRunner_u32_u32_u32_u32, wasm_WasmRunner_2f23b};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn CheckMemoryEquals(builder: *mut TestingModuleBuilder, index: usize, expected: *const vector_JsType) {
    let mem_start = TestingModuleBuilder::raw_mem_start_u8(builder) as *const u8;
    let mem_end = TestingModuleBuilder::raw_mem_end_u8(builder) as *const u8;
    let mem_size = rt::ptr_diff(mem_end, mem_start) as usize;
    let _cmp = CmpLEImpl_usize_usize(index, mem_size);
    rt::check!(_cmp, V8_Fatal, c"index <= mem_size");
    let _cmp = CmpLEImpl_usize_usize(index.wrapping_add(vector_JsType::size(expected)), mem_size);
    rt::check!(_cmp, V8_Fatal, c"index + expected.size() <= mem_size");
    for i in 0..vector_JsType::size(expected) {
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            *vector_JsType::op_index_const(expected, i),
            *mem_start.add(index.wrapping_add(i)),
        );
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

pub unsafe fn CheckMemoryEqualsFollowedByZeroes(builder: *mut TestingModuleBuilder, expected: *const vector_JsType) {
    CheckMemoryEquals(builder, 0, expected);
    CheckMemoryEqualsZero(
        builder,
        vector_JsType::size(expected),
        (TestingModuleBuilder::mem_size(builder) as usize).wrapping_sub(vector_JsType::size(expected)),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ff1e_8ff1e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryInit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                51,
            ),
            __Cr_unique_ptr_ff1e_8ff1e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test>>(
                    TestFactoryImpl::<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInit_Test>::internal_new_ee1bc(),
                );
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d0ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryInit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_d0ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test>>(
                    TestFactoryImpl::<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInit_Test>::internal_new_58263(),
                );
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        base_ArrayVector_T_243_66e3b::<u8, 10>(RunWasm_MemoryInit_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryInit as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // All zeroes.
    CheckMemoryEqualsZero(WasmRunnerBase::builder(r as *mut WasmRunnerBase), 0, kWasmPageSize);
    // Copy all bytes from data segment 0, to memory at [10, 20).
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 10, 0, 10),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(10, 0, 10)");
    {
        let mut t_2 = rt::room!([u8; 20]);
        rt::temp!(t_1, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_1.p(),
                initializer_list::<u8> {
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
    // Copy bytes in range [5, 10) from data segment 0, to memory at [0, 5).
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 5, 5),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, 5, 5)");
    {
        let mut t_4 = rt::room!([u8; 20]);
        rt::temp!(t_3, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_3.p(),
                initializer_list::<u8> {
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
    // Copy 0 bytes does nothing.
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 10, 1, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(10, 1, 0)");
    {
        let mut t_6 = rt::room!([u8; 20]);
        rt::temp!(t_5, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_5.p(),
                initializer_list::<u8> {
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
    // Copy 0 at end of memory region or data segment is OK.
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            kWasmPageSize as u32,
            0,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(kWasmPageSize, 0, 0)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a9a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryInitOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_0a9a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBoundsData_Test,
                >::internal_new_37c81());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4502);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryInitOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_4502::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBoundsData_Test,
                >::internal_new_772d0());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        base_ArrayVector_T_243_66e3b::<u8, 10>(RunWasm_MemoryInitOutOfBoundsData_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryInit as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    let last_5_bytes = (kWasmPageSize - 5) as u32;
    // Failing memory.init should not have any effect.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize - 5) as u32,
            0,
            6,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize - 5, 0, 6)");
    {
        let mut t_2 = rt::room!([u8; 5]);
        rt::temp!(t_1, vector_JsType);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_1.p(),
                initializer_list::<u8> {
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
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 5, 6),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 5, 6)");
    {
        let mut t_4 = rt::room!([u8; 5]);
        rt::temp!(t_3, vector_JsType);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_3.p(),
                initializer_list::<u8> {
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b705);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryInitOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_b705::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryInitOutOfBounds_Test,
                >::internal_new_6f148());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff9f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryInitOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_ff9f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryInitOutOfBounds_Test,
                >::internal_new_0af62());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        base_ArrayVector_T_243_66e3b::<u8, 65536>(RunWasm_MemoryInitOutOfBounds_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kNumericPrefix as u8,
                kExprMemoryInit as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 12] as *const u8,
            __size_: 12,
        },
    );
    // OK, copy the full data segment to memory.
    CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 0, kWasmPageSize as u32);
    // Source range must not be out of bounds.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            1,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 1, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            1000,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 1000, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            kWasmPageSize as u32,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, kWasmPageSize, 1)");
    // Destination range must not be out of bounds.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, 0, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1000,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1000, 0, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            kWasmPageSize as u32,
            0,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize, 0, 1)");
    // Copy 0 out-of-bounds fails if target is invalid.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize + 1) as u32,
            0,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize + 1, 0, 0)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            (kWasmPageSize + 1) as u32,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, kWasmPageSize + 1, 0)");
    // Make sure bounds aren't checked with 32-bit wrapping.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, 1, 0xFFFFFFFF),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, 1, 0xFFFFFFFF)");
}

pub static RunWasm_MemoryInitOutOfBounds_data: rt::Const<[u8; kWasmPageSize]> = rt::Const::new(rt::zeroed());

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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bd5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_2bd5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test>>(
                    TestFactoryImpl::<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopy_Test>::internal_new_e7367(),
                );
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_76b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test>>(
                    TestFactoryImpl::<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopy_Test>::internal_new_217b8(),
                );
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    let mem = TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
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
    // Copy from [1, 8] to [10, 16].
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 10, 1, 8),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(10, 1, 8)");
    {
        let mut t_2 = rt::room!([u8; 17]);
        rt::temp!(t_1, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_1.p(),
                initializer_list::<u8> {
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
    // Copy 0 bytes does nothing.
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 10, 2, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(10, 2, 0)");
    {
        let mut t_4 = rt::room!([u8; 17]);
        rt::temp!(t_3, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_3.p(),
                initializer_list::<u8> {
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
    // Copy 0 at end of memory region is OK.
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            kWasmPageSize as u32,
            0,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(kWasmPageSize, 0, 0)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            kWasmPageSize as u32,
            0,
        ),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f5a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryCopyOverlapping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_5f5a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOverlapping_Test,
                >::internal_new_1e5bb());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_23b9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryCopyOverlapping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_23b9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOverlapping_Test,
                >::internal_new_54bab());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    let mem = TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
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
    // Copy from [0, 3] -> [2, 5]. The copy must not overwrite 30 before copying
    // it (i.e. cannot copy forward in this case).
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 2, 0, 3),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(2, 0, 3)");
    {
        let mut t_2 = rt::room!([u8; 5]);
        rt::temp!(t_1, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_1.p(),
                initializer_list::<u8> {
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
    // Copy from [2, 5] -> [0, 3]. The copy must not write the first 10 (i.e.
    // cannot copy backward in this case).
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 2, 3),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, 2, 3)");
    {
        let mut t_4 = rt::room!([u8; 5]);
        rt::temp!(t_3, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_3.p(),
                initializer_list::<u8> {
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9716);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryCopyOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                184,
            ),
            unique_ptr_9716::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBoundsData_Test,
                >::internal_new_46ac5());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ff1e_9ff1e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryCopyOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                184,
            ),
            __Cr_unique_ptr_ff1e_9ff1e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBoundsData_Test,
                >::internal_new_ad77e());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    let mem = TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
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
        rt::temp!(t_1, vector_JsType);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_1.p(),
                initializer_list::<u8> {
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
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, last_5_bytes, 0, 6),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(last_5_bytes, 0, 6)");
    {
        let mut t_4 = rt::room!([u8; 5]);
        rt::temp!(t_3, vector_JsType);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_3.p(),
                initializer_list::<u8> {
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
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            last_5_bytes,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, last_5_bytes, kWasmPageSize)");
    {
        let mut t_6 = rt::room!([u8; 5]);
        rt::temp!(t_5, vector_JsType);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_5.p(),
                initializer_list::<u8> {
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
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            last_5_bytes,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(last_5_bytes, 0, kWasmPageSize)");
    {
        let mut t_8 = rt::room!([u8; 5]);
        rt::temp!(t_7, vector_JsType);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), last_5_bytes as usize, {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_7.p(),
                initializer_list::<u8> {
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da41);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryCopyOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_da41::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryCopyOutOfBounds_Test,
                >::internal_new_02321());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9972);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryCopyOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_9972::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryCopyOutOfBounds_Test,
                >::internal_new_9e9e9());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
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
    // Copy full range is OK.
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, 0, kWasmPageSize)");
    // Source range must not be out of bounds.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            1,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 1, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            1000,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, 1000, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            kWasmPageSize as u32,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, kWasmPageSize, 1)");
    // Destination range must not be out of bounds.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, 0, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1000,
            0,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1000, 0, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            kWasmPageSize as u32,
            0,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize, 0, 1)");
    // Copy 0 out-of-bounds fails if target is invalid.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize + 1) as u32,
            0,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize + 1, 0, 0)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0,
            (kWasmPageSize + 1) as u32,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(0, kWasmPageSize + 1, 0)");
    // Make sure bounds aren't checked with 32-bit wrapping.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, 1, 0xFFFFFFFF),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9039);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryFill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_9039::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test>>(
                    TestFactoryImpl::<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFill_Test>::internal_new_66751(),
                );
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c038);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryFill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_c038::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test>>(
                    TestFactoryImpl::<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFill_Test>::internal_new_19af6(),
                );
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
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
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, 33, 5),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(1, 33, 5)");
    {
        let mut t_2 = rt::room!([u8; 6]);
        rt::temp!(t_1, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_1.p(),
                initializer_list::<u8> {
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
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 4, 66, 4),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(4, 66, 4)");
    {
        let mut t_4 = rt::room!([u8; 8]);
        rt::temp!(t_3, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_3.p(),
                initializer_list::<u8> {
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
    // Fill 0 bytes does nothing.
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 4, 66, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(4, 66, 0)");
    {
        let mut t_6 = rt::room!([u8; 8]);
        rt::temp!(t_5, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_5.p(),
                initializer_list::<u8> {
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
    // Fill 0 at end of memory region is OK.
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            kWasmPageSize as u32,
            66,
            0,
        ),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d7e9_0d7e9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryFillValueWrapsToByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                261,
            ),
            __Cr_unique_ptr_d7e9_0d7e9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillValueWrapsToByte_Test,
                >::internal_new_85dea());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e98);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryFillValueWrapsToByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                261,
            ),
            unique_ptr_0e98::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillValueWrapsToByte_Test,
                >::internal_new_f5bd2());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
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
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0, 1000, 3),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0, 1000, 3)");
    let expected: u8 = 232 & 255;
    {
        let mut t_2 = rt::room!([u8; 3]);
        rt::temp!(t_1, vector_JsType);
        CheckMemoryEqualsFollowedByZeroes(WasmRunnerBase::builder(r as *mut WasmRunnerBase), {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_1.p(),
                initializer_list::<u8> {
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dfb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryFillOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                273,
            ),
            unique_ptr_1dfb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBoundsData_Test,
                >::internal_new_4de0d());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc12);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryFillOutOfBoundsData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    273,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                273,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                273,
            ),
            unique_ptr_fc12::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBoundsData_Test,
                >::internal_new_03ac0());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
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
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize - 5) as u32,
            v as u32,
            999,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize - 5, v, 999)");
    {
        let mut t_2 = rt::room!([u8; 6]);
        rt::temp!(t_1, vector_JsType);
        CheckMemoryEquals(WasmRunnerBase::builder(r as *mut WasmRunnerBase), kWasmPageSize - 6, {
            vector_JsType::__Cr_ctor_T_25fe7(
                t_1.p(),
                initializer_list::<u8> {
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0c99);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryFillOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_0c99::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_MemoryFillOutOfBounds_Test,
                >::internal_new_91c47());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6fae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryFillOutOfBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_6fae::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_MemoryFillOutOfBounds_Test,
                >::internal_new_6f06a());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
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
    // Destination range must not be out of bounds.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1,
            v as u32,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1, v, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            1000,
            v as u32,
            kWasmPageSize as u32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(1000, v, kWasmPageSize)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            kWasmPageSize as u32,
            v as u32,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize, v, 1)");
    // Fill 0 out-of-bounds still fails.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            (kWasmPageSize + 1) as u32,
            v as u32,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call(kWasmPageSize + 1, v, 0)");
    // Make sure bounds aren't checked with 32-bit wrapping.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        CommonWasmRunner_u32_u32_u32_u32::Call_u32(r as *mut CommonWasmRunner_u32_u32_u32_u32, 1, v as u32, 0xFFFFFFFF),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4585);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_DataDropTwice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    305,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                305,
            ),
            unique_ptr_4585::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test>>(
                    TestFactoryImpl::<RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropTwice_Test>::internal_new_36e65(),
                );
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4e6b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_DataDropTwice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    305,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                305,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                305,
            ),
            unique_ptr_4e6b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test>>(
                    TestFactoryImpl::<RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropTwice_Test>::internal_new_82b70(),
                );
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
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        base_ArrayVector_T_243_66e3b::<u8, 1>(RunWasm_DataDropTwice_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kNumericPrefix as u8,
                kExprDataDrop as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0,
            ] as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call()");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6870);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_DataDropThenMemoryInit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_6870::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_DataDropThenMemoryInit_Test,
                >::internal_new_47b28());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3923);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_DataDropThenMemoryInit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_3923::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_DataDropThenMemoryInit_Test,
                >::internal_new_75e18());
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
    rt::local!(r, wasm_WasmRunner_2f23b<u32>);
    wasm_WasmRunner_2f23b::<u32>::wasm_ctor_TestExecutionTier_91_74aa3(r, execution_tier);
    let _r = rt::guard(r);
    TestingModuleBuilder::AddMemory(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        kWasmPageSize as u32,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        address_type::kI32,
        __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
    );
    TestingModuleBuilder::AddPassiveDataSegment(
        WasmRunnerBase::builder(r as *mut WasmRunnerBase),
        base_ArrayVector_T_243_66e3b::<u8, 10>(RunWasm_DataDropThenMemoryInit_data.p()),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[
                kNumericPrefix as u8,
                kExprDataDrop as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                kExprI32Const as u8,
                2 & (1u8 << 7).wrapping_sub(1),
                kNumericPrefix as u8,
                kExprMemoryInit as u8,
                0 & (1u8 << 7).wrapping_sub(1),
                0,
                kExprI32Const as u8,
                0,
            ] as *const [u8; 15] as *const u8,
            __size_: 15,
        },
    );
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        wasm_CommonWasmRunner_43501::<u32>::wasm_Call_d6b87(r as *mut wasm_CommonWasmRunner_43501<u32>),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == r.Call()");
}

pub static RunWasm_DataDropThenMemoryInit_data: rt::Const<[u8; 10]> = rt::Const::new([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);

pub unsafe fn TestTableCopyInbounds(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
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
        initializer_list::<u8> {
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
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, i); // nop
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0.0,
            0,
            i,
            kTableSize - i,
        );
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
            r as *mut CommonWasmRunner_u32_u32_u32_u32,
            0.0,
            i,
            0,
            kTableSize - i,
        );
        i += 1;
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1863_21863);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyInboundsFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                347,
            ),
            __Cr_unique_ptr_1863_21863::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom0To0_Test,
                >::internal_new_6d701());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e4ac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyInboundsFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_e4ac::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom0To0_Test,
                >::internal_new_a03e4());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyInboundsFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    351,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                351,
            ),
            unique_ptr_12ec::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom3To0_Test,
                >::internal_new_39210());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ecc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyInboundsFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    351,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                351,
            ),
            unique_ptr_4ecc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom3To0_Test,
                >::internal_new_96de3());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a814);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyInboundsFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                355,
            ),
            unique_ptr_a814::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom5To9_Test,
                >::internal_new_a3507());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb13);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyInboundsFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                355,
            ),
            unique_ptr_fb13::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom5To9_Test,
                >::internal_new_f55af());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c2d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyInboundsFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    359,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                359,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                359,
            ),
            unique_ptr_c2d6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyInboundsFrom6To6_Test,
                >::internal_new_e8191());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyInboundsFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    359,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                359,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                359,
            ),
            unique_ptr_4b5f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyInboundsFrom6To6_Test,
                >::internal_new_a13a5());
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
    table: DirectHandle<WasmTableObject>,
    args: DirectHandle<Object>,
    args_4: DirectHandle<Object>,
    args_5: DirectHandle<Object>,
    args_6: DirectHandle<Object>,
    args_7: DirectHandle<Object>,
) {
    let args_length: u32 = 5;
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        WasmTableObject::current_length(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        args_length,
    );
    rt::check!(_cmp, V8_Fatal, c"table->current_length() == args_length");
    let mut handles: [DirectHandle<Object>; 5] = [args, args_4, args_5, args_6, args_7];
    for i in 0..args_length {
        rt::check!(
            WasmTableObject::Get(isolate, table, i)
                .is_identical_to_711::<Object>(*(&raw mut handles as *mut DirectHandle<Object>).offset(i as isize)),
            V8_Fatal,
            c"WasmTableObject::Get(isolate, table, i).is_identical_to(handles[i])"
        );
    }
}

pub unsafe fn CheckTableCall_2a35(
    isolate: *mut Isolate,
    table: DirectHandle<WasmTableObject>,
    r: *mut WasmRunner_u32_u32_u32_u32,
    function_index: u32,
    args: f64,
    args_6: f64,
    args_7: f64,
    args_8: f64,
    args_9: f64,
) {
    let args_length: u32 = 5;
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        WasmTableObject::current_length(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        args_length,
    );
    rt::check!(_cmp, V8_Fatal, c"table->current_length() == args_length");
    let mut expected: [f64; 5] = [args, args_6, args_7, args_8, args_9];
    for i in 0..args_length {
        let mut buffer: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_84c5b::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            i as f64,
        ))];
        WasmRunnerBase::CheckCallApplyViaJS(
            r as *mut WasmRunnerBase,
            *(&raw mut expected as *mut f64).offset(i as isize),
            function_index,
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut buffer)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
    }
}

pub unsafe fn TestTableCopyElems(execution_tier: TestExecutionTier, table_dst: i32, table_src: i32) {
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let sigs = rt::room!(TestSignatures);
    rt::local!(r, WasmRunner_u32_u32_u32_u32);
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    let kTableSize: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index =
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::i_v());
    for i in 0..kTableSize {
        let fn_ = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_v(), c"f".as_ptr());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            fn_,
            initializer_list::<u8> {
                __begin_: &[kExprI32Const as u8, (i & (1u32 << 7).wrapping_sub(1)) as u8] as *const [u8; 2]
                    as *const u8,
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
        initializer_list::<u8> {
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
    let table = internal_handle_T_Isolate_ptr_72_3c72b::<WasmTableObject>(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmTableObject>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                WasmTrustedInstanceData::tables(
                    TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                table_dst as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, kTableSize);
    let f0 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 0);
    let f1 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 1);
    let f2 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 2);
    let f3 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 3);
    let f4 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 4);
    if table_dst == table_src {
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f0, f1, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 1);
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f1, f1, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 2);
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f1, f2, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 3, 0, 2);
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f1, f2, f2, f1, f2);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 1, 0, 2);
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f1, f1, f2, f1, f2);
    } else {
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f0, f1, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 1);
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f1, f1, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 1, 2);
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f1, f2, f2, f3, f4);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 3, 0, 2);
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f1, f2, f2, f0, f1);
        CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 1, 0, 2);
        CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f1, f0, f1, f0, f1);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fda2_5fda2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyElemsFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                449,
            ),
            __Cr_unique_ptr_fda2_5fda2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom0To0_Test,
                >::internal_new_59c89());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_709c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyElemsFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    449,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                449,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                449,
            ),
            unique_ptr_709c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom0To0_Test,
                >::internal_new_57548());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ac6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyElemsFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                453,
            ),
            unique_ptr_3ac6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom3To0_Test,
                >::internal_new_32013());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_51f7_251f7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyElemsFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    453,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                453,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                453,
            ),
            __Cr_unique_ptr_51f7_251f7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom3To0_Test,
                >::internal_new_af06e());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c7c3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyElemsFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                457,
            ),
            unique_ptr_c7c3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom5To9_Test,
                >::internal_new_92465());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c55a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyElemsFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    457,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                457,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                457,
            ),
            unique_ptr_c55a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom5To9_Test,
                >::internal_new_a0b9c317cd32b73a());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyElemsFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    461,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                461,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                461,
            ),
            unique_ptr_c1be::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyElemsFrom6To6_Test,
                >::internal_new_4067f());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_adaf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyElemsFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    461,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                461,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                461,
            ),
            unique_ptr_adaf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyElemsFrom6To6_Test,
                >::internal_new_b57f6());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    let kTableSize: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index =
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::i_v());
    for i in 0..kTableSize {
        let fn_ = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_v(), c"f".as_ptr());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            fn_,
            initializer_list::<u8> {
                __begin_: &[kExprI32Const as u8, (i & (1u32 << 7).wrapping_sub(1)) as u8] as *const [u8; 2]
                    as *const u8,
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
    let call = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_i(), c"call".as_ptr());
    WasmFunctionCompiler::Build_initializer_list_const_u8(
        call,
        initializer_list::<u8> {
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
        initializer_list::<u8> {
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
    let table = internal_handle_T_Isolate_ptr_72_3c72b::<WasmTableObject>(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmTableObject>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                WasmTrustedInstanceData::tables(
                    TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                table_dst as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if table_dst == table_src {
        CheckTableCall_2a35(
            isolate,
            DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table),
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
            DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table),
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
            DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table),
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
            DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table),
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
            DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table),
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
            DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table),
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
            DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table),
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
            DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table),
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09f8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyCallsTo0From0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    519,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                519,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                519,
            ),
            unique_ptr_09f8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo0From0_Test,
                >::internal_new_57f1a());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a49);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyCallsTo0From0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    519,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                519,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                519,
            ),
            unique_ptr_0a49::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo0From0_Test,
                >::internal_new_345b5());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c175);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyCallsTo3From0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_c175::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo3From0_Test,
                >::internal_new_c4467());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f583);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyCallsTo3From0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    523,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                523,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                523,
            ),
            unique_ptr_f583::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo3From0_Test,
                >::internal_new_131d3());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_017f_b017f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyCallsTo5From9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    527,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                527,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                527,
            ),
            __Cr_unique_ptr_017f_b017f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo5From9_Test,
                >::internal_new_3b8b4());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5942);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyCallsTo5From9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    527,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                527,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                527,
            ),
            unique_ptr_5942::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo5From9_Test,
                >::internal_new_5f526());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ca7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyCallsTo6From6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                531,
            ),
            unique_ptr_9ca7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyCallsTo6From6_Test,
                >::internal_new_1c7b5());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d519_7d519);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyCallsTo6From6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                531,
            ),
            __Cr_unique_ptr_d519_7d519::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyCallsTo6From6_Test,
                >::internal_new_64553());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
    let _r = rt::guard(r);
    let kTableSize: u32 = 5;
    rt::local!(function_indexes, [u16; 5]);
    let sig_index =
        TestingModuleBuilder::AddSignature(WasmRunnerBase::builder(r as *mut WasmRunnerBase), TestSignatures::i_v());
    for i in 0..kTableSize {
        let fn_ = WasmRunnerBase::NewFunction(r as *mut WasmRunnerBase, TestSignatures::i_v(), c"f".as_ptr());
        WasmFunctionCompiler::Build_initializer_list_const_u8(
            fn_,
            initializer_list::<u8> {
                __begin_: &[kExprI32Const as u8, (i & (1u32 << 7).wrapping_sub(1)) as u8] as *const [u8; 2]
                    as *const u8,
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
        initializer_list::<u8> {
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
    let table = internal_handle_T_Isolate_ptr_72_3c72b::<WasmTableObject>(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<WasmTableObject>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                WasmTrustedInstanceData::tables(
                    TestingModuleBuilder::trusted_instance_data(WasmRunnerBase::builder(r as *mut WasmRunnerBase))
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                )
                .op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                table_dst as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // Fill the dst table with values from the src table, to make checks easier.
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, kTableSize);
    let f0 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 0);
    let f1 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 1);
    let f2 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 2);
    let f3 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 3);
    let f4 = WasmTableObject::Get(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), 4);
    CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f0, f1, f2, f3, f4);
    // Failing table.copy should not have any effect.
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 3735928559.0, 3, 0, 3);
    CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f0, f1, f2, f3, f4);
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 3735928559.0, 0, 4, 2);
    CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f0, f1, f2, f3, f4);
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        3,
        0,
        99,
    );
    CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f0, f1, f2, f3, f4);
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        0,
        1,
        99,
    );
    CheckTable_5150(isolate, DirectHandle::<WasmTableObject>::internal_new_T_674_f08ef(table), f0, f1, f2, f3, f4);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e102);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOobWritesFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    590,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                590,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                590,
            ),
            unique_ptr_e102::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom0To0_Test,
                >::internal_new_77526());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1711);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOobWritesFrom0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    590,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                590,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                590,
            ),
            unique_ptr_1711::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom0To0_Test,
                >::internal_new_d93e1());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4560);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOobWritesFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                594,
            ),
            unique_ptr_4560::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom3To0_Test,
                >::internal_new_d4a32());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfc8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOobWritesFrom3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    594,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                594,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                594,
            ),
            unique_ptr_dfc8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom3To0_Test,
                >::internal_new_30e55());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a050);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOobWritesFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                598,
            ),
            unique_ptr_a050::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom5To9_Test,
                >::internal_new_577b2());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3d2a_b3d2a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOobWritesFrom5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    598,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                598,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                598,
            ),
            __Cr_unique_ptr_3d2a_b3d2a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom5To9_Test,
                >::internal_new_acb4b());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8493);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOobWritesFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    602,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                602,
            ),
            unique_ptr_8493::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOobWritesFrom6To6_Test,
                >::internal_new_04575());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1304);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOobWritesFrom6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    602,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                602,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                602,
            ),
            unique_ptr_1304::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOobWritesFrom6To6_Test,
                >::internal_new_e6638());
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
    WasmRunner_u32_u32_u32_u32::wasm_ctor_TestExecutionTier_91_1d714(r, execution_tier);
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
        initializer_list::<u8> {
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
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, 1); // nop
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(r as *mut CommonWasmRunner_u32_u32_u32_u32, 0.0, 0, 0, kTableSize); // nop
    CommonWasmRunner_u32_u32_u32_u32::CheckCallViaJS(
        r as *mut CommonWasmRunner_u32_u32_u32_u32,
        3735928559.0,
        0,
        0,
        kTableSize + 1,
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5d32_15d32);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOob1From0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    644,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                644,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                644,
            ),
            __Cr_unique_ptr_5d32_15d32::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From0To0_Test,
                >::internal_new_00c9c());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a371);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOob1From0To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    644,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                644,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                644,
            ),
            unique_ptr_a371::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From0To0_Test,
                >::internal_new_d3b05());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5dad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOob1From3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    648,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                648,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                648,
            ),
            unique_ptr_5dad::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From3To0_Test,
                >::internal_new_c6935());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a5f6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOob1From3To0".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    648,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                648,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                648,
            ),
            unique_ptr_a5f6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From3To0_Test,
                >::internal_new_dfa58());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1083);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOob1From5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                652,
            ),
            unique_ptr_1083::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From5To9_Test,
                >::internal_new_58669());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4272);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOob1From5To9".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                652,
            ),
            unique_ptr_4272::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From5To9_Test,
                >::internal_new_69716());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c192);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_TableCopyOob1From6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    656,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                656,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                656,
            ),
            unique_ptr_c192::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmLiftoff_TableCopyOob1From6To6_Test,
                >::internal_new_30f8f());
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_559c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmBulkMemoryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_TableCopyOob1From6To6".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    656,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                656,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-bulk-memory-unittest.cc".as_ptr(),
                656,
            ),
            unique_ptr_559c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test>,
                >(TestFactoryImpl::<
                    RunWasmBulkMemoryTest_RunWasmTurbofan_TableCopyOob1From6To6_Test,
                >::internal_new_dd559());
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
