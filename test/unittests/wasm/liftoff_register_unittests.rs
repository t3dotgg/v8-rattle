// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-register-unittests.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_d74a_cd74a, __Cr_unique_ptr_fea1_cfea1, make_unique_T_712, unique_ptr_0f52, unique_ptr_d6d0,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::safepoint_table::{SafepointTableBuilder, SafepointTableBuilder_Safepoint};
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{r11, r8, r9, rax, rbp, rcx, rdx, rsp, xmm0};
use crate::src::common::globals::{kSimd128Size, kSystemPointerSize};
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::simulator::internal_GeneratedCode_f6563;
use crate::src::utils::allocation::jit_permission;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffAssembler;
use crate::src::wasm::baseline::liftoff_register::{
    LiftoffRegList, LiftoffRegister, kFpCacheRegList, kFpReg, kGpCacheRegList, kGpReg,
};
use crate::test_::common::assembler_tester::{AllocateAssemblerBuffer, TestingAssemblerBuffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithIsolateAndZone, GetTypeId_WasmRegisterTest,
};
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTest {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTest_vtable {
    pub destroy: unsafe fn(*mut WasmRegisterTest),
    pub delete: unsafe fn(*mut WasmRegisterTest),
    pub SetUp: unsafe fn(*mut WasmRegisterTest),
    pub TearDown: unsafe fn(*mut WasmRegisterTest),
    pub TestBody: unsafe fn(*mut WasmRegisterTest),
    pub Setup: unsafe fn(*mut WasmRegisterTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmRegisterTest_VTABLE: rt::Const<(rt::VTable<WasmRegisterTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmRegisterTest_vtable {
        destroy: WasmRegisterTest::dtor,
        delete: |p0| unsafe {
            WasmRegisterTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmRegisterTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WasmRegisterTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test {
    pub base: WasmRegisterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test_vtable {
    pub destroy: unsafe fn(*mut WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test),
    pub delete: unsafe fn(*mut WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test),
    pub SetUp: unsafe fn(*mut WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test),
    pub TearDown: unsafe fn(*mut WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test),
    pub TestBody: unsafe fn(*mut WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test),
    pub Setup:
        unsafe fn(*mut WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test_VTABLE: rt::Const<(
    rt::VTable<WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test_vtable {
        destroy: WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test::dtor,
        delete: |p0| unsafe {
            WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // GP reg selection criteria: an even and an odd register belonging to
        // separate adjacent pairs, and contained in kLiftoffAssemblerGpCacheRegs
        // for the given platform.
        let input = LiftoffRegList::new_LiftoffRegister_007f(
            LiftoffRegister::from_code(kGpReg, 1),
            LiftoffRegister::from_code(kGpReg, 2),
            LiftoffRegister::from_code(kFpReg, 1),
            LiftoffRegister::from_code(kFpReg, 4),
        );
        let expected = input.op_or(LiftoffRegList::new_LiftoffRegister_LiftoffRegister(
            LiftoffRegister::from_code(kFpReg, 0),
            LiftoffRegister::from_code(kFpReg, 5),
        ));
        let actual = input.SpreadSetBitsToAdjacentFpRegs();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_LiftoffRegList_LiftoffRegList(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"actual".as_ptr(),
                &raw const expected,
                &raw const actual,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmRegisterTest::ctor(this as *mut WasmRegisterTest);
        (*this).base.base.vptr =
            &raw const WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test_test_info_() {
    *WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d6d0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmRegisterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpreadSetBitsToAdjacentFpRegs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTypeId_WasmRegisterTest(),
            SuiteApiResolver::<WasmRegisterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<WasmRegisterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                48,
            ),
            unique_ptr_d6d0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test>>(
                    TestFactoryImpl::<WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test>::internal_new_c88fc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmRegisterTest_SpreadSetBitsToAdjacentFpRegs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRegisterTest::dtor(this as *mut WasmRegisterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test),
    pub delete: unsafe fn(*mut LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test),
    pub SetUp: unsafe fn(*mut LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test),
    pub TearDown: unsafe fn(*mut LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test),
    pub TestBody: unsafe fn(*mut LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test),
    pub Setup: unsafe fn(
        *mut LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_vtable {
        destroy: LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test::dtor,
        delete: |p0| unsafe {
            LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let check_frame_alignment =
            LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_TestBody_Lambda { this_: this };
        // Test spill offsets spanning even, odd, and sub-slot (4-byte) boundaries:
        // 32 bytes (4 slots), 36 bytes (4.5 slots), 40 bytes (5 slots, odd),
        // 44 bytes (5.5 slots), 48 bytes (6 slots, even).
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for feedback_vector_slot in rt::values(range_1.begin(), range_1.end()) {
                {
                    rt::local!(t_2, [i32; 5]);
                    *(t_2 as *mut i32) = 32;
                    *(t_2 as *mut i32).add(1) = 36;
                    *(t_2 as *mut i32).add(2) = 40;
                    *(t_2 as *mut i32).add(3) = 44;
                    *(t_2 as *mut i32).add(4) = 48;
                    let range_2 = initializer_list::<i32> { __begin_: t_2 as *const i32, __size_: 5 };
                    for spill_offset in rt::values(range_2.begin(), range_2.end()) {
                        LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_TestBody_Lambda::call(
                            &raw const check_frame_alignment,
                            feedback_vector_slot,
                            spill_offset,
                        );
                    }
                }
            }
        }
    }
}

pub static LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_test_info_() {
    *LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f52);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AlignFrameSizeAndPatchPrepareStackFrame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                84,
            ),
            unique_ptr_0f52::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test>,
                >(TestFactoryImpl::<
                    LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test,
                >::internal_new_5e915());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_TestBody_Lambda {
    pub this_: *mut LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test,
}

impl LiftoffFrameAlignmentTest_AlignFrameSizeAndPatchPrepareStackFrame_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, feedback_vector_slot: bool, used_spill_offset: i32) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assm, LiftoffAssembler);
        LiftoffAssembler::ctor(
            assm,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                (*this).this_ as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assm = rt::guard(assm);
        MacroAssemblerBase::set_root_array_available(assm as *mut MacroAssemblerBase, false);
        rt::local!(safepoint_table_builder, SafepointTableBuilder);
        SafepointTableBuilder::ctor(
            safepoint_table_builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                (*this).this_ as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _safepoint_table_builder = rt::guard(safepoint_table_builder);
        // Set up the fixed header slots below rbp the same way Liftoff does:
        // - Without feedback_vector_slot: EnterFrame(StackFrame::WASM) pushes 2
        //   slots (frame type marker and instance data).
        // - With feedback_vector_slot: WasmLiftoffFrameSetup pushes 3 slots (frame
        //   type marker, instance data, and feedback vector), plus a zero into the
        //   4th slot (the OSR target slot at rbp - kOSRTargetOffset) when
        //   V8_X64_16BYTE_STACK_ALIGNMENT_BOOL is enabled.
        MacroAssembler::EnterFrame(assm as *mut MacroAssembler, StackFrame::WASM);
        if feedback_vector_slot {
            MacroAssembler::Push_Immediate(assm as *mut MacroAssembler, Immediate::new(0));
        }
        let prepare_offset = LiftoffAssembler::PrepareStackFrame(assm);
        LiftoffAssembler::RecordUsedSpillOffset(assm, used_spill_offset);
        LiftoffAssembler::AlignFrameSize(assm);
        LiftoffAssembler::PatchPrepareStackFrame(
            assm,
            prepare_offset,
            safepoint_table_builder,
            feedback_vector_slot,
            /* stack_param_slots= */ 0,
            /* stack_return_slots= */ 0,
        );
        Assembler::movq_Register_Register(assm as *mut Assembler, rax, rbp);
        Assembler::subq_Register_Register(assm as *mut Assembler, rax, rsp);
        Assembler::movq_Register_Register(assm as *mut Assembler, rcx, rsp);
        Assembler::andq_Register_Immediate(assm as *mut Assembler, rcx, Immediate::new(0xF));
        Assembler::shlq_Register(assm as *mut Assembler, rcx, Immediate::new(32));
        Assembler::orq_Register_Register(assm as *mut Assembler, rax, rcx);
        MacroAssembler::LeaveFrame(assm as *mut MacroAssembler, StackFrame::WASM);
        Assembler::ret_(assm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            assm as *mut Assembler,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                (*this).this_ as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut fn_ = <internal_GeneratedCode_f6563<isize>>::internal_FromBuffer_Isolate_ptr_u8_ptr_ddc55(
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                (*this).this_ as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = <internal_GeneratedCode_f6563<isize>>::internal_Call_d48a2(&raw mut fn_);
        let allocated_bytes_below_rbp = (result & 0xFFFFFFFF) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"allocated_bytes_below_rbp".as_ptr(),
                c"assm.GetTotalFrameSize()".as_ptr(),
                &raw const allocated_bytes_below_rbp,
                &LiftoffAssembler::GetTotalFrameSize(assm),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let expected_bytes = RoundUp_i32(used_spill_offset, kSystemPointerSize as isize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected_bytes".as_ptr(),
                c"assm.GetTotalFrameSize()".as_ptr(),
                &raw const expected_bytes,
                &LiftoffAssembler::GetTotalFrameSize(assm),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test),
    pub delete: unsafe fn(*mut LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test),
    pub SetUp: unsafe fn(*mut LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test),
    pub TearDown: unsafe fn(*mut LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test),
    pub TestBody: unsafe fn(*mut LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test),
    pub Setup: unsafe fn(
        *mut LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_vtable {
        destroy: LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test::dtor,
        delete: |p0| unsafe {
            LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let check_push_pop =
            LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_TestBody_Lambda { this_: this };
        let gp0 = LiftoffRegister::new_Register(rax);
        let gp1 = LiftoffRegister::new_Register(rcx);
        let gp2 = LiftoffRegister::new_Register(rdx);
        let fp0 = LiftoffRegister::new_XMMRegister(xmm0);
        LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_TestBody_Lambda::call(
            &raw const check_push_pop,
            LiftoffRegList::new_LiftoffRegister(gp0),
        );
        LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_TestBody_Lambda::call(
            &raw const check_push_pop,
            LiftoffRegList::new_LiftoffRegister_LiftoffRegister(gp0, gp1),
        );
        LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_TestBody_Lambda::call(
            &raw const check_push_pop,
            LiftoffRegList::new_LiftoffRegister_5c2b(gp0, gp1, gp2),
        );
        LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_TestBody_Lambda::call(
            &raw const check_push_pop,
            LiftoffRegList::new_LiftoffRegister_LiftoffRegister(gp0, fp0),
        );
        LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_TestBody_Lambda::call(
            &raw const check_push_pop,
            LiftoffRegList::new_LiftoffRegister_5c2b(gp0, gp1, fp0),
        );
    }
}

pub static LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_test_info_() {
    *LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fea1_cfea1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PushAndPopRegistersAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    154,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                154,
            ),
            __Cr_unique_ptr_fea1_cfea1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test>,
                >(TestFactoryImpl::<
                    LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test,
                >::internal_new_403b7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_TestBody_Lambda {
    pub this_: *mut LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test,
}

impl LiftoffFrameAlignmentTest_PushAndPopRegistersAlignment_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, regs: LiftoffRegList) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assm, LiftoffAssembler);
        LiftoffAssembler::ctor(
            assm,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                (*this).this_ as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assm = rt::guard(assm);
        MacroAssemblerBase::set_root_array_available(assm as *mut MacroAssemblerBase, false);
        rt::local!(safepoint_table_builder, SafepointTableBuilder);
        SafepointTableBuilder::ctor(
            safepoint_table_builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                (*this).this_ as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _safepoint_table_builder = rt::guard(safepoint_table_builder);
        MacroAssembler::EnterFrame(assm as *mut MacroAssembler, StackFrame::WASM);
        Assembler::movq_Register_Register(assm as *mut Assembler, r8, rsp);
        LiftoffAssembler::PushRegisters(assm, regs);
        rt::local!(safepoint, SafepointTableBuilder_Safepoint);
        SafepointTableBuilder::DefineSafepoint(safepoint, safepoint_table_builder, assm as *mut Assembler, 0);
        let _safepoint = rt::guard(safepoint);
        LiftoffAssembler::RecordSpillsInSafepoint(assm, safepoint, regs, LiftoffRegList::new(), 0);
        // Measure how many bytes PushRegisters allocated on the stack and check
        // {rsp & 15 == 0} while registers are pushed.
        Assembler::movq_Register_Register(assm as *mut Assembler, r9, r8);
        Assembler::subq_Register_Register(assm as *mut Assembler, r9, rsp);
        Assembler::movq_Register_Register(assm as *mut Assembler, r11, rsp);
        Assembler::andq_Register_Immediate(assm as *mut Assembler, r11, Immediate::new(0xF));
        LiftoffAssembler::PopRegisters(assm, regs);
        // Verify PopRegisters restored rsp back to r8.
        Assembler::subq_Register_Register(assm as *mut Assembler, r8, rsp);
        Assembler::shlq_Register(assm as *mut Assembler, r8, Immediate::new(16));
        Assembler::orq_Register_Register(assm as *mut Assembler, r8, r11);
        Assembler::shlq_Register(assm as *mut Assembler, r8, Immediate::new(32));
        Assembler::orq_Register_Register(assm as *mut Assembler, r9, r8);
        Assembler::movq_Register_Register(assm as *mut Assembler, rax, r9);
        MacroAssembler::LeaveFrame(assm as *mut MacroAssembler, StackFrame::WASM);
        Assembler::ret_(assm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            assm as *mut Assembler,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                (*this).this_ as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut fn_ = <internal_GeneratedCode_f6563<isize>>::internal_FromBuffer_Isolate_ptr_u8_ptr_ddc55(
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                (*this).this_ as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = <internal_GeneratedCode_f6563<isize>>::internal_Call_d48a2(&raw mut fn_);
        let pushed_bytes = (result & 0xFFFFFFFF) as i32;
        let leftover_bytes = (result >> 48) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"leftover_bytes".as_ptr(),
                &0,
                &raw const leftover_bytes,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let expected_gp_slots = regs.op_and(kGpCacheRegList).GetNumRegsSet() as i32;
        let expected_fp_bytes = (regs.op_and(kFpCacheRegList).GetNumRegsSet() as i32).wrapping_mul(kSimd128Size);
        let expected_bytes = expected_gp_slots.wrapping_mul(kSystemPointerSize).wrapping_add(expected_fp_bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected_bytes".as_ptr(),
                c"pushed_bytes".as_ptr(),
                &raw const expected_bytes,
                &raw const pushed_bytes,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected_bytes / kSystemPointerSize".as_ptr(),
                c"assm.OolSpillCount()".as_ptr(),
                &(expected_bytes / kSystemPointerSize),
                &LiftoffAssembler::OolSpillCount(assm),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test_vtable {
    pub destroy: unsafe fn(*mut LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test),
    pub delete: unsafe fn(*mut LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test),
    pub SetUp: unsafe fn(*mut LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test),
    pub TearDown: unsafe fn(*mut LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test),
    pub TestBody: unsafe fn(*mut LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test),
    pub Setup: unsafe fn(
        *mut LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test_VTABLE: rt::Const<(
    rt::VTable<LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test_vtable {
        destroy: LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test::dtor,
        delete: |p0| unsafe {
            LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut t_1 = rt::room!([u32; 3]);
            *(&raw mut t_1 as *mut u32) = 8;
            *(&raw mut t_1 as *mut u32).add(1) = 16;
            *(&raw mut t_1 as *mut u32).add(2) = 40;
            let range_1 = initializer_list::<u32> { __begin_: &raw mut t_1 as *const u32, __size_: 3 };
            for size in rt::values(range_1.begin(), range_1.end()) {
                let mut buffer = AllocateAssemblerBuffer(
                    AssemblerBase::kDefaultBufferSize as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    jit_permission::kMapAsJittable,
                );
                let _buffer = rt::guard(&raw mut buffer);
                rt::local!(assm, LiftoffAssembler);
                LiftoffAssembler::ctor(
                    assm,
                    WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                    ),
                    TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
                );
                let _assm = rt::guard(assm);
                MacroAssemblerBase::set_root_array_available(assm as *mut MacroAssemblerBase, false);
                MacroAssembler::EnterFrame(assm as *mut MacroAssembler, StackFrame::WASM);
                Assembler::movq_Register_Register(assm as *mut Assembler, r8, rsp);
                LiftoffAssembler::AllocateStackSlot(assm, rcx, size);
                Assembler::movq_Register_Register(assm as *mut Assembler, rax, r8);
                Assembler::subq_Register_Register(assm as *mut Assembler, rax, rsp);
                Assembler::movq_Register_Register(assm as *mut Assembler, r9, rsp);
                Assembler::andq_Register_Immediate(assm as *mut Assembler, r9, Immediate::new(0xF));
                LiftoffAssembler::DeallocateStackSlot(assm, size);
                Assembler::subq_Register_Register(assm as *mut Assembler, r8, rsp);
                Assembler::shlq_Register(assm as *mut Assembler, r8, Immediate::new(16));
                Assembler::orq_Register_Register(assm as *mut Assembler, r8, r9);
                Assembler::shlq_Register(assm as *mut Assembler, r8, Immediate::new(32));
                Assembler::orq_Register_Register(assm as *mut Assembler, rax, r8);
                MacroAssembler::LeaveFrame(assm as *mut MacroAssembler, StackFrame::WASM);
                Assembler::ret_(assm as *mut Assembler, 0);
                let mut desc = CodeDesc::new();
                Assembler::GetCode(
                    assm as *mut Assembler,
                    WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<TestWithIsolate>,
                    ),
                    &raw mut desc,
                );
                TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
                let mut fn_ = <internal_GeneratedCode_f6563<isize>>::internal_FromBuffer_Isolate_ptr_u8_ptr_ddc55(
                    WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                        this as *const WithInternalIsolateMixin<TestWithIsolate>,
                    ),
                    {
                        let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                        TestingAssemblerBuffer::start(this_2)
                    },
                );
                let result = <internal_GeneratedCode_f6563<isize>>::internal_Call_d48a2(&raw mut fn_);
                let allocated_bytes = (result & 0xFFFFFFFF) as i32;
                let leftover_bytes = (result >> 48) as i32;
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"0".as_ptr(),
                        c"leftover_bytes".as_ptr(),
                        &0,
                        &raw const leftover_bytes,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_5, AssertHelper);
                            Message::ctor(t_3.p());
                            let a_4 = t_3.live() as *const Message;
                            AssertHelper::ctor(
                                t_5.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                                253,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_5.live(), a_4);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"static_cast<int32_t>(size)".as_ptr(),
                        c"allocated_bytes".as_ptr(),
                        &(size as i32),
                        &raw const allocated_bytes,
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_6, Message);
                            rt::temp!(t_8, AssertHelper);
                            Message::ctor(t_6.p());
                            let a_7 = t_6.live() as *const Message;
                            AssertHelper::ctor(
                                t_8.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                                260,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_8.live(), a_7);
                        }
                    }
                }
            }
        }
    }
}

pub static LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test_test_info_() {
    *LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d74a_cd74a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateAndDeallocateStackSlotAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    222,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                222,
            ),
            __Cr_unique_ptr_d74a_cd74a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test>,
                >(TestFactoryImpl::<
                    LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test,
                >::internal_new_449aa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffFrameAlignmentTest_AllocateAndDeallocateStackSlotAlignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
