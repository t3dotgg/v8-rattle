// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-memory64-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_145e_1145e, __Cr_unique_ptr_4fcf_44fcf, make_unique_T_712, unique_ptr_447a, unique_ptr_8bf0,
    unique_ptr_b0aa, unique_ptr_bd48, unique_ptr_ca39, unique_ptr_ceab,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::macros::base_bit_cast_T_144_78137;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_VectorOf_T_256_28c37;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::logging::CmpEQImpl_i32_isize;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::tagged_impl::Print_1_usize;
use crate::src::wasm::wasm_constants::{
    kDataSectionCode, kMemory64WithMaximum, kMemorySectionCode, kWasmMagic, kWasmPageSize, kWasmVersion,
};
use crate::src::wasm::wasm_module::address_type;
use crate::src::wasm::wasm_opcodes::{kExprEnd, kExprI64Const, kExprLocalGet, kExprMemoryGrow, kExprMemorySize};
use crate::src::wasm::wasm_result::ErrorThrower;
use crate::test_::common::wasm::wasm_macro_gen::LoadStoreOpcodeOf;
use crate::test_::common::wasm::wasm_module_runner::CompileAndInstantiateForTesting;
use crate::test_::common::wasm::wasm_run_utils::{
    TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, test_execution_tier, wasm_CommonWasmRunner_43501,
    wasm_CommonWasmRunner_ed68f,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{WasmExecutionTestBase, wasm_WasmRunner_2f23b, wasm_WasmRunner_97b6d};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64Runner<ReturnType, ParamTypes0> {
    pub base: wasm_WasmRunner_97b6d<ReturnType, ParamTypes0>,
    pub _of: std::marker::PhantomData<(ReturnType, ParamTypes0)>,
}

impl<ReturnType: Copy, ParamTypes0: Copy> rt::Destroy for Memory64Runner<ReturnType, ParamTypes0> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Memory64Runner<ReturnType, ParamTypes0>) {
        Memory64Runner::<ReturnType, ParamTypes0>::dtor(this)
    }
}

impl<ReturnType: Copy, ParamTypes0: Copy> Memory64Runner<ReturnType, ParamTypes0> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        wasm_WasmRunner_97b6d::<ReturnType, ParamTypes0>::dtor(
            this as *mut wasm_WasmRunner_97b6d<ReturnType, ParamTypes0>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64Runner_usize {
    pub base: wasm_WasmRunner_2f23b<usize>,
}

impl rt::Destroy for Memory64Runner_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut Memory64Runner_usize) { Memory64Runner_usize::dtor(this) }
}

impl Memory64Runner_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        wasm_WasmRunner_2f23b::<usize>::dtor(this as *mut wasm_WasmRunner_2f23b<usize>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_WasmRunner_2f23b::<usize>::wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_1e8c0(this as *mut wasm_WasmRunner_2f23b<usize>, execution_tier, &mut std::ptr::null_mut::<rt::c_void>(), c"main".as_ptr() as *const [i8; 5]);
    }

    #[inline]
    pub unsafe fn AddMemoryElems_u8(this: *mut Self, count: u32) -> *mut u8 {
        TestingModuleBuilder::AddMemoryElems_u8(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            count,
            address_type::kI64,
        )
    }
}

impl Memory64Runner<isize, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_fee6f(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_WasmRunner_97b6d::<isize, isize>::wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_3d268(this as *mut wasm_WasmRunner_97b6d<isize, isize>, execution_tier, &mut std::ptr::null_mut::<rt::c_void>(), c"main".as_ptr() as *const [i8; 5]);
    }

    #[inline]
    pub unsafe fn AddMemory(
        this: *mut Self,
        size: u32,
        max_size: usize,
        shared: StrongAlias<SharedFlagTag, bool>,
    ) -> *mut u8 {
        TestingModuleBuilder::AddMemory(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            size,
            shared,
            address_type::kI64,
            __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(max_size),
        )
    }
}

impl Memory64Runner<u32, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_TestExecutionTier_5681e(this: *mut Self, execution_tier: TestExecutionTier) {
        wasm_WasmRunner_97b6d::<u32, usize>::wasm_ctor_mutrtcvoid_i8_array_ref_TestExecutionTier_mutrtcvoid_ref_i8_array_ref_9_4d2c0(this as *mut wasm_WasmRunner_97b6d<u32, usize>, execution_tier, &mut std::ptr::null_mut::<rt::c_void>(), c"main".as_ptr() as *const [i8; 5]);
    }

    #[inline]
    pub unsafe fn AddMemoryElems_u32(this: *mut Self, count: u32) -> *mut u32 {
        TestingModuleBuilder::AddMemoryElems::<u32>(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            count,
            address_type::kI64,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmLiftoff_Load_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmLiftoff_Load_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_Load_Test),
    pub delete: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_Load_Test),
    pub SetUp: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_Load_Test),
    pub TearDown: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_Load_Test),
    pub TestBody: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_Load_Test),
    pub Setup: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_Load_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmMemory64Test_RunWasmLiftoff_Load_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64Test_RunWasmLiftoff_Load_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64Test_RunWasmLiftoff_Load_Test_vtable {
        destroy: RunWasmMemory64Test_RunWasmLiftoff_Load_Test::dtor,
        delete: |p0| unsafe {
            RunWasmMemory64Test_RunWasmLiftoff_Load_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmMemory64Test_RunWasmLiftoff_Load_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmMemory64Test_RunWasmLiftoff_Load_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmMemory64Test_RunWasmLiftoff_Load_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Load(test_execution_tier::kLiftoff); }
}

pub static RunWasmMemory64Test_RunWasmLiftoff_Load_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmLiftoff_Load_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmLiftoff_Load_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_b0aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmMemory64Test_RunWasmLiftoff_Load_Test>>(
                    TestFactoryImpl::<RunWasmMemory64Test_RunWasmLiftoff_Load_Test>::internal_new_75efc5336abca16e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmMemory64Test_RunWasmLiftoff_Load_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmTurbofan_Load_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmTurbofan_Load_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_Load_Test),
    pub delete: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_Load_Test),
    pub SetUp: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_Load_Test),
    pub TearDown: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_Load_Test),
    pub TestBody: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_Load_Test),
    pub Setup: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_Load_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmMemory64Test_RunWasmTurbofan_Load_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64Test_RunWasmTurbofan_Load_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64Test_RunWasmTurbofan_Load_Test_vtable {
        destroy: RunWasmMemory64Test_RunWasmTurbofan_Load_Test::dtor,
        delete: |p0| unsafe {
            RunWasmMemory64Test_RunWasmTurbofan_Load_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmMemory64Test_RunWasmTurbofan_Load_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmMemory64Test_RunWasmTurbofan_Load_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmMemory64Test_RunWasmTurbofan_Load_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_Load(test_execution_tier::kTurbofan); }
}

pub static RunWasmMemory64Test_RunWasmTurbofan_Load_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmTurbofan_Load_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmTurbofan_Load_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_447a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_447a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmMemory64Test_RunWasmTurbofan_Load_Test>>(
                    TestFactoryImpl::<RunWasmMemory64Test_RunWasmTurbofan_Load_Test>::internal_new_dc282(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmMemory64Test_RunWasmTurbofan_Load_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_Load(execution_tier: TestExecutionTier) {
    rt::local!(r, Memory64Runner<u32, usize>);
    Memory64Runner::<u32, usize>::wasm_ctor_TestExecutionTier_5681e(r, execution_tier);
    let _r = rt::guard(r);
    let memory = Memory64Runner::<u32, usize>::AddMemoryElems_u32(r, (kWasmPageSize / size_of::<i32>()) as u32);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, LoadStoreOpcodeOf(MachineType::Int32(), false) as u8, 0, 0]
                as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0)");
    *memory.add(0) = 0x12345678;
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0x12345678,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x12345678 == r.Call(0)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0x123456,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x123456 == r.Call(1)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0x1234,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            2,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x1234 == r.Call(2)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0x12,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            3,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x12 == r.Call(3)");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            4,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x0 == r.Call(4)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            usize::MAX,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(-1))) & 0xFFFFFFFF");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            kWasmPageSize,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(kWasmPageSize))) & 0xFFFFFFFF");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            kWasmPageSize - 3,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(kWasmPageSize - 3))) & 0xFFFFFFFF");
    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
        0,
        wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            kWasmPageSize - 4,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0x0 == r.Call(kWasmPageSize - 4)");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
        0xDEADBEEF,
        base_bit_cast_T_144_78137::<u32>(&wasm_CommonWasmRunner_ed68f::<u32, usize>::wasm_Call_usize_4ac64(
            r as *mut wasm_CommonWasmRunner_ed68f<u32, usize>,
            1 << 32,
        )) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(uint64_t{1} << 32))) & 0xFFFFFFFF");
}

// TODO(clemensb): Test atomic instructions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test),
    pub delete: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test),
    pub SetUp: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test),
    pub TearDown: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test),
    pub TestBody: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test),
    pub Setup: unsafe fn(
        *mut RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_vtable {
        destroy: RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test::dtor,
        delete: |p0| unsafe {
            RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(clemensb): Test atomic instructions.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // TODO(clemensb): Test atomic instructions.

        RunWasm_InitExpression(test_execution_tier::kLiftoff);
    }
}

pub static RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4fcf_44fcf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_InitExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            __Cr_unique_ptr_4fcf_44fcf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test>>(
                    TestFactoryImpl::<RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test>::internal_new_ddcd8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test),
    pub delete: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test),
    pub SetUp: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test),
    pub TearDown: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test),
    pub TestBody: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test),
    pub Setup: unsafe fn(
        *mut RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_vtable {
        destroy: RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test::dtor,
        delete: |p0| unsafe {
            RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(clemensb): Test atomic instructions.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // TODO(clemensb): Test atomic instructions.

        RunWasm_InitExpression(test_execution_tier::kTurbofan);
    }
}

pub static RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ceab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_InitExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            unique_ptr_ceab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test>>(
                    TestFactoryImpl::<RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test>::internal_new_f28cb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_InitExpression(execution_tier: TestExecutionTier) {
    let isolate = WasmExecutionTestBase::InitIsolateOnce();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(thrower, ErrorThrower);
    ErrorThrower::ctor(thrower, isolate, c"TestMemory64InitExpression".as_ptr());
    let _thrower = rt::guard(thrower);
    //
    //
    //
    //
    //
    let data: [u8; 25] = [
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        /* maximum size */ kMemorySectionCode as u8,
        4,
        (1i32 & ((1 << 7) - 1)) as u8,
        /* type */ kMemory64WithMaximum,
        /* initial size */ 1,
        2,
        /* data bytes */ kDataSectionCode as u8,
        9,
        (1i32 & ((1 << 7) - 1)) as u8,
        /* linear memory index */ 0,
        kExprI64Const as u8,
        ((0xFFFFisize & ((1 << 7) - 1)) | 0x80) as u8,
        (((0xFFFFisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((0xFFFFisize >> 14) & ((1 << 7) - 1)) as u8,
        /* destination offset */ kExprEnd as u8,
        /* source size */ (1i32 & ((1 << 7) - 1)) as u8,
        b'c',
    ];
    CompileAndInstantiateForTesting(isolate, thrower, base_VectorOf_T_256_28c37::<u8, 25>(&raw const data));
    if ErrorThrower::error(thrower) {
        Print_1_usize(ErrorThrower::Reify(thrower).internal_op_deref_const_6bcd5().base.base);
        rt::fatal!(V8_Fatal, c"compile or instantiate error");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test),
    pub delete: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test),
    pub SetUp: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test),
    pub TearDown: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test),
    pub TestBody: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test),
    pub Setup:
        unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test_vtable {
        destroy: RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test::dtor,
        delete: |p0| unsafe {
            RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemorySize(test_execution_tier::kLiftoff); }
}

pub static RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bf0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_8bf0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test>>(
                    TestFactoryImpl::<RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test>::internal_new_cdcc0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmMemory64Test_RunWasmLiftoff_MemorySize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test),
    pub delete: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test),
    pub SetUp: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test),
    pub TearDown: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test),
    pub TestBody: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test),
    pub Setup:
        unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test_vtable {
        destroy: RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test::dtor,
        delete: |p0| unsafe {
            RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemorySize(test_execution_tier::kTurbofan); }
}

pub static RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca39);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_ca39::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test>>(
                    TestFactoryImpl::<RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test>::internal_new_8149d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmMemory64Test_RunWasmTurbofan_MemorySize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemorySize(execution_tier: TestExecutionTier) {
    rt::local!(r, Memory64Runner_usize);
    Memory64Runner_usize::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let kNumPages: i32 = 13;
    Memory64Runner_usize::AddMemoryElems_u8(r, (13 * kWasmPageSize) as u32);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> { __begin_: &[kExprMemorySize as u8, 0] as *const [u8; 2] as *const u8, __size_: 2 },
    );
    let _cmp = CmpEQImpl_i32_usize(
        kNumPages,
        wasm_CommonWasmRunner_43501::<usize>::wasm_Call_49c6f(r as *mut wasm_CommonWasmRunner_43501<usize>),
    );
    rt::check!(_cmp, V8_Fatal, c"kNumPages == r.Call()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test),
    pub delete: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test),
    pub Setup:
        unsafe fn(*mut RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test_vtable {
        destroy: RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryGrow(test_execution_tier::kLiftoff); }
}

pub static RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd48);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                102,
            ),
            unique_ptr_bd48::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test>>(
                    TestFactoryImpl::<RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test>::internal_new_fef46(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmMemory64Test_RunWasmLiftoff_MemoryGrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test_vtable {
    pub destroy: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test),
    pub delete: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test),
    pub SetUp: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test),
    pub TearDown: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test),
    pub TestBody: unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test),
    pub Setup:
        unsafe fn(*mut RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test_VTABLE: rt::Const<(
    rt::VTable<RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test_vtable {
        destroy: RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test::dtor,
        delete: |p0| unsafe {
            RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_MemoryGrow(test_execution_tier::kTurbofan); }
}

pub static RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_145e_1145e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                102,
            ),
            __Cr_unique_ptr_145e_1145e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test>>(
                    TestFactoryImpl::<RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test>::internal_new_735b9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunWasmMemory64Test_RunWasmTurbofan_MemoryGrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

pub unsafe fn RunWasm_MemoryGrow(execution_tier: TestExecutionTier) {
    rt::local!(r, Memory64Runner<isize, isize>);
    Memory64Runner::<isize, isize>::wasm_ctor_TestExecutionTier_fee6f(r, execution_tier);
    let _r = rt::guard(r);
    Memory64Runner::<isize, isize>::AddMemory(
        r,
        kWasmPageSize as u32,
        13 * kWasmPageSize,
        StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprMemoryGrow as u8, 0] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    let _cmp = CmpEQImpl_i32_isize(
        1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            6,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(6)");
    let _cmp = CmpEQImpl_i32_isize(
        7,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"7 == r.Call(1)");
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            -1,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(-1)");
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            1 << 31,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(int64_t{1} << 31)");
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            1 << 32,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(int64_t{1} << 32)");
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            1 << 33,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(int64_t{1} << 33)");
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            1 << 63,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(int64_t{1} << 63)");
    // Above the maximum of 13.
    let _cmp = CmpEQImpl_i32_isize(
        -1,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            6,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(6)");
    // Just at the maximum of 13.
    let _cmp = CmpEQImpl_i32_isize(
        8,
        wasm_CommonWasmRunner_ed68f::<isize, isize>::wasm_Call_isize_553a5(
            r as *mut wasm_CommonWasmRunner_ed68f<isize, isize>,
            5,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"8 == r.Call(5)");
}
