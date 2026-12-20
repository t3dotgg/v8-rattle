// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/run-wasm-memory64-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::copies::base::logging::{CmpEQImpl_i32_isize, CmpEQImpl_i32_u32, CmpEQImpl_u32_u32};
use crate::src::copies::base::macros::bit_cast_u32_u32;
use crate::src::copies::lib::initializer_list::initializer_list_const_u8;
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
    TestExecutionTier, TestingModuleBuilder, WasmRunnerBase, test_execution_tier,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_288e_712_5288e, __Cr_make_unique_3d4c_712_43d4c, __Cr_make_unique_9f2d_712_69f2d,
    __Cr_make_unique_f73f_712_df73f, __Cr_unique_ptr_145e_1145e, __Cr_unique_ptr_4fcf_44fcf, make_unique_1d2d,
    make_unique_3365, make_unique_4960, make_unique_7fc2, unique_ptr_447a, unique_ptr_8bf0, unique_ptr_b0aa,
    unique_ptr_bd48, unique_ptr_ca39, unique_ptr_ceab,
};
use crate::test_::unittests::copies::src::base::vector::base_VectorOf_u8_array_ref_u8_array_ref_256_dcf31;
use crate::test_::unittests::copies::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_isize_isize, CommonWasmRunner_u32_usize, CommonWasmRunner_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_isize_isize, WasmRunner_u32_usize, WasmRunner_usize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64Runner_isize_isize {
    pub base: WasmRunner_isize_isize,
}

impl rt::Destroy for Memory64Runner_isize_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut Memory64Runner_isize_isize) { Memory64Runner_isize_isize::dtor(this) }
}

impl Memory64Runner_isize_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunner_isize_isize::dtor(this as *mut WasmRunner_isize_isize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64Runner_u32_usize {
    pub base: WasmRunner_u32_usize,
}

impl rt::Destroy for Memory64Runner_u32_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut Memory64Runner_u32_usize) { Memory64Runner_u32_usize::dtor(this) }
}

impl Memory64Runner_u32_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunner_u32_usize::dtor(this as *mut WasmRunner_u32_usize); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Memory64Runner_usize {
    pub base: WasmRunner_usize,
}

impl rt::Destroy for Memory64Runner_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut Memory64Runner_usize) { Memory64Runner_usize::dtor(this) }
}

impl Memory64Runner_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunner_usize::dtor(this as *mut WasmRunner_usize); }
}

impl Memory64Runner_isize_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        WasmRunner_isize_isize::ctor_mutrtcvoid_i8_array_ref(
            this as *mut WasmRunner_isize_isize,
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            c"main".as_ptr() as *const [i8; 5],
        );
    }
}

impl Memory64Runner_u32_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        WasmRunner_u32_usize::ctor_mutrtcvoid_i8_array_ref(
            this as *mut WasmRunner_u32_usize,
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            c"main".as_ptr() as *const [i8; 5],
        );
    }
}

impl Memory64Runner_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, execution_tier: TestExecutionTier) {
        WasmRunner_usize::ctor_mutrtcvoid_i8_array_ref(
            this as *mut WasmRunner_usize,
            execution_tier,
            &mut std::ptr::null_mut::<rt::c_void>(),
            c"main".as_ptr() as *const [i8; 5],
        );
    }
}

impl Memory64Runner_u32_usize {
    #[inline]
    pub unsafe fn AddMemoryElems_u32(this: *mut Self, count: u32) -> *mut u32 {
        TestingModuleBuilder::AddMemoryElems_u32(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            count,
            address_type::kI64,
        )
    }
}

impl Memory64Runner_usize {
    #[inline]
    pub unsafe fn AddMemoryElems_u8(this: *mut Self, count: u32) -> *mut u8 {
        TestingModuleBuilder::AddMemoryElems_u8(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            count,
            address_type::kI64,
        )
    }
}

impl Memory64Runner_isize_isize {
    #[inline]
    pub unsafe fn AddMemory(this: *mut Self, size: u32, max_size: usize, shared: SharedFlag) -> *mut u8 {
        TestingModuleBuilder::AddMemory(
            WasmRunnerBase::builder(this as *mut WasmRunnerBase),
            size,
            shared,
            address_type::kI64,
            optional_usize::__Cr_new_usize_ref_0_usize_ref_389_976c8(max_size),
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b0aa);
        string::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_b0aa::release({
                *t_4.p() = make_unique_4960();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_447a);
        string::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_447a::release({
                *t_4.p() = __Cr_make_unique_9f2d_712_69f2d();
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
    rt::large!(r, Memory64Runner_u32_usize);
    Memory64Runner_u32_usize::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let memory = Memory64Runner_u32_usize::AddMemoryElems_u32(r, (kWasmPageSize / size_of::<i32>()) as u32);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[kExprLocalGet as u8, 0, LoadStoreOpcodeOf(MachineType::Int32(), false) as u8, 0, 0]
                as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    let _cmp = CmpEQImpl_i32_u32(0, CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, 0));
    rt::check!(_cmp, V8_Fatal, c"0 == r.Call(0)");
    *memory.add(0) = 0x12345678;
    let _cmp = CmpEQImpl_i32_u32(0x12345678, CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, 0));
    rt::check!(_cmp, V8_Fatal, c"0x12345678 == r.Call(0)");
    let _cmp = CmpEQImpl_i32_u32(0x123456, CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, 1));
    rt::check!(_cmp, V8_Fatal, c"0x123456 == r.Call(1)");
    let _cmp = CmpEQImpl_i32_u32(0x1234, CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, 2));
    rt::check!(_cmp, V8_Fatal, c"0x1234 == r.Call(2)");
    let _cmp = CmpEQImpl_i32_u32(0x12, CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, 3));
    rt::check!(_cmp, V8_Fatal, c"0x12 == r.Call(3)");
    let _cmp = CmpEQImpl_i32_u32(0, CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, 4));
    rt::check!(_cmp, V8_Fatal, c"0x0 == r.Call(4)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        bit_cast_u32_u32(&CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, usize::MAX))
            & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(-1))) & 0xFFFFFFFF");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        bit_cast_u32_u32(&CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, kWasmPageSize))
            & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(kWasmPageSize))) & 0xFFFFFFFF");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        bit_cast_u32_u32(&CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, kWasmPageSize - 3))
            & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(kWasmPageSize - 3))) & 0xFFFFFFFF");
    let _cmp =
        CmpEQImpl_i32_u32(0, CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, kWasmPageSize - 4));
    rt::check!(_cmp, V8_Fatal, c"0x0 == r.Call(kWasmPageSize - 4)");
    let _cmp = CmpEQImpl_u32_u32(
        0xDEADBEEF,
        bit_cast_u32_u32(&CommonWasmRunner_u32_usize::Call(r as *mut CommonWasmRunner_u32_usize, 1 << 32)) & 0xFFFFFFFF,
    );
    rt::check!(_cmp, V8_Fatal, c"0xDEADBEEF == (base::bit_cast<uint32_t>(r.Call(uint64_t{1} << 32))) & 0xFFFFFFFF");
}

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
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_InitExpression(test_execution_tier::kLiftoff); }
}

pub static RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmLiftoff_InitExpression_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4fcf_44fcf);
        string::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_InitExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            __Cr_unique_ptr_4fcf_44fcf::release({
                *t_4.p() = __Cr_make_unique_3d4c_712_43d4c();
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
    }

    pub unsafe fn TestBody(this: *mut Self) { RunWasm_InitExpression(test_execution_tier::kTurbofan); }
}

pub static RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_test_info_() {
    *RunWasmMemory64Test_RunWasmTurbofan_InitExpression_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ceab);
        string::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_InitExpression".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                63,
            ),
            unique_ptr_ceab::release({
                *t_4.p() = make_unique_1d2d();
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
    let mut thrower = rt::room!(ErrorThrower);
    ErrorThrower::ctor(&raw mut thrower, isolate, c"TestMemory64InitExpression".as_ptr());
    let _thrower = rt::guard(&raw mut thrower);
    let data: [u8; 25] = [
        kWasmMagic as u8,
        (kWasmMagic >> 8) as u8,
        (kWasmMagic >> 16) as u8,
        (kWasmMagic >> 24) as u8,
        kWasmVersion as u8,
        (kWasmVersion >> 8) as u8,
        (kWasmVersion >> 16) as u8,
        (kWasmVersion >> 24) as u8,
        kMemorySectionCode as u8,
        4,
        (1i32 & ((1 << 7) - 1)) as u8,
        kMemory64WithMaximum,
        1,
        2,
        kDataSectionCode as u8,
        9,
        (1i32 & ((1 << 7) - 1)) as u8,
        0,
        kExprI64Const as u8,
        ((0xFFFFisize & ((1 << 7) - 1)) | 0x80) as u8,
        (((0xFFFFisize >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
        ((0xFFFFisize >> 14) & ((1 << 7) - 1)) as u8,
        kExprEnd as u8,
        (1i32 & ((1 << 7) - 1)) as u8,
        b'c',
    ];
    CompileAndInstantiateForTesting(
        isolate,
        &raw mut thrower,
        base_VectorOf_u8_array_ref_u8_array_ref_256_dcf31(&raw const data),
    );
    if ErrorThrower::error(&raw const thrower) {
        Print_1_usize(ErrorThrower::Reify(&raw mut thrower).op_deref().base.base);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bf0);
        string::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_8bf0::release({
                *t_4.p() = __Cr_make_unique_f73f_712_df73f();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ca39);
        string::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemorySize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    92,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                92,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                92,
            ),
            unique_ptr_ca39::release({
                *t_4.p() = make_unique_7fc2();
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
    rt::large!(r, Memory64Runner_usize);
    Memory64Runner_usize::ctor(r, execution_tier);
    let _r = rt::guard(r);
    let kNumPages: i32 = 13;
    Memory64Runner_usize::AddMemoryElems_u8(r, (kNumPages as usize).wrapping_mul(kWasmPageSize) as u32);
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 { __begin_: &[kExprMemorySize as u8, 0] as *const [u8; 2] as *const u8, __size_: 2 },
    );
    let _cmp = CmpEQImpl_i32_usize(kNumPages, CommonWasmRunner_usize::Call(r as *mut CommonWasmRunner_usize));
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd48);
        string::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmLiftoff_MemoryGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                102,
            ),
            unique_ptr_bd48::release({
                *t_4.p() = make_unique_3365();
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_145e_1145e);
        string::ctor_0(t_1.p(), c"RunWasmMemory64Test".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunWasmTurbofan_MemoryGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/run-wasm-memory64-unittest.cc".as_ptr(),
                102,
            ),
            __Cr_unique_ptr_145e_1145e::release({
                *t_4.p() = __Cr_make_unique_288e_712_5288e();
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
    rt::large!(r, Memory64Runner_isize_isize);
    Memory64Runner_isize_isize::ctor(r, execution_tier);
    let _r = rt::guard(r);
    Memory64Runner_isize_isize::AddMemory(
        r,
        kWasmPageSize as u32,
        13 * kWasmPageSize,
        SharedFlag::base_new_bool_ref_758fd(false),
    );
    WasmRunnerBase::Build_initializer_list_const_u8(
        r as *mut WasmRunnerBase,
        initializer_list_const_u8 {
            __begin_: &[kExprLocalGet as u8, 0, kExprMemoryGrow as u8, 0] as *const [u8; 4] as *const u8,
            __size_: 4,
        },
    );
    let _cmp = CmpEQImpl_i32_isize(1, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, 6));
    rt::check!(_cmp, V8_Fatal, c"1 == r.Call(6)");
    let _cmp = CmpEQImpl_i32_isize(7, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, 1));
    rt::check!(_cmp, V8_Fatal, c"7 == r.Call(1)");
    let _cmp = CmpEQImpl_i32_isize(-1, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, -1));
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(-1)");
    let _cmp =
        CmpEQImpl_i32_isize(-1, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, 1 << 31));
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(int64_t{1} << 31)");
    let _cmp =
        CmpEQImpl_i32_isize(-1, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, 1 << 32));
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(int64_t{1} << 32)");
    let _cmp =
        CmpEQImpl_i32_isize(-1, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, 1 << 33));
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(int64_t{1} << 33)");
    let _cmp =
        CmpEQImpl_i32_isize(-1, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, 1 << 63));
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(int64_t{1} << 63)");
    let _cmp = CmpEQImpl_i32_isize(-1, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, 6));
    rt::check!(_cmp, V8_Fatal, c"-1 == r.Call(6)");
    let _cmp = CmpEQImpl_i32_isize(8, CommonWasmRunner_isize_isize::Call(r as *mut CommonWasmRunner_isize_isize, 5));
    rt::check!(_cmp, V8_Fatal, c"8 == r.Call(5)");
}
