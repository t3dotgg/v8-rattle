// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-register-unittests.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrLiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest,
    UniquePtrLiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest,
    UniquePtrLiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest, UniquePtrTestingAssemblerBuffer,
    UniquePtrWasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::codegen::assembler::AssemblerBase;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::safepoint_table::{SafepointTableBuilder, SafepointTableBuilderSafepoint};
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{R11, R8, R9, RAX, RBP, RCX, RDX, RSP, Register, XMM0};
use crate::src::common::globals::{SIMD128_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::macros::round_up_x_i32;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::simulator::GeneratedCode_3;
use crate::src::utils::allocation::JitPermission;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffAssembler;
use crate::src::wasm::baseline::liftoff_register::{
    FP_CACHE_REG_LIST, GP_CACHE_REG_LIST, LiftoffRegList, LiftoffRegister, RegClass,
};
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_isolate_and_zone, get_type_id_wasm_register_test,
};
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTest {
    pub base: Test,
}

impl WasmRegisterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const WASM_REGISTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTestVtable {
    pub destroy: unsafe fn(*mut WasmRegisterTest),
    pub delete: unsafe fn(*mut WasmRegisterTest),
    pub set_up: unsafe fn(*mut WasmRegisterTest),
    pub tear_down: unsafe fn(*mut WasmRegisterTest),
    pub test_body: unsafe fn(*mut WasmRegisterTest),
    pub setup: unsafe fn(*mut WasmRegisterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_REGISTER_TEST_VTABLE: rt::Const<(rt::VTable<WasmRegisterTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmRegisterTestVtable {
        destroy: WasmRegisterTest::destroy,
        delete: |p0| unsafe {
            WasmRegisterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest {
    pub base: WasmRegisterTest,
}

impl WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // GP reg selection criteria: an even and an odd register belonging to
        // separate adjacent pairs, and contained in kLiftoffAssemblerGpCacheRegs
        // for the given platform.
        let input = LiftoffRegList::with_regs_liftoff_register(
            LiftoffRegister::from_code(RegClass::GpReg, 1),
            LiftoffRegister::from_code(RegClass::GpReg, 2),
            LiftoffRegister::from_code(RegClass::FpReg, 1),
            LiftoffRegister::from_code(RegClass::FpReg, 4),
        );
        let expected = input.bitor(LiftoffRegList::with_regs_3::<LiftoffRegister>(
            LiftoffRegister::from_code(RegClass::FpReg, 0),
            LiftoffRegister::from_code(RegClass::FpReg, 5),
        ));
        let actual = input.spread_set_bits_to_adjacent_fp_regs();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<LiftoffRegList, LiftoffRegList>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"actual".as_ptr(),
                &raw const expected,
                &raw const actual,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmRegisterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpreadSetBitsToAdjacentFpRegs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_register_test(),
            SuiteApiResolver::<WasmRegisterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<WasmRegisterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                48,
            ),
            UniquePtrWasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest>>(TestFactoryImplVtable::<WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest>::new_wasm_register_test_spread_set_bits_to_adjacent_fp_regs_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmRegisterTest::construct(this as *mut WasmRegisterTest);
        (*this).base.base.vptr =
            &raw const WASM_REGISTER_TEST_SPREAD_SET_BITS_TO_ADJACENT_FP_REGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmRegisterTest::destroy(this as *mut WasmRegisterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTestVtable {
    pub destroy: unsafe fn(*mut WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest),
    pub delete: unsafe fn(*mut WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest),
    pub set_up: unsafe fn(*mut WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest),
    pub tear_down: unsafe fn(*mut WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest),
    pub test_body: unsafe fn(*mut WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest),
    pub setup: unsafe fn(*mut WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_REGISTER_TEST_SPREAD_SET_BITS_TO_ADJACENT_FP_REGS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTestVtable {
        destroy: WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest::destroy,
        delete: |p0| unsafe {
            WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_frame_alignment =
            LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTestTestBodyClosure { this_: this };
        // Test spill offsets spanning even, odd, and sub-slot (4-byte) boundaries:
        // 32 bytes (4 slots), 36 bytes (4.5 slots), 40 bytes (5 slots, odd),
        // 44 bytes (5.5 slots), 48 bytes (6 slots, even).
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool> { __begin: &raw mut t as *const bool, __size: 2 };
            for feedback_vector_slot in rt::values(range.begin(), range.end()) {
                {
                    rt::local!(t_2, [i32; 5]);
                    *(t_2 as *mut i32) = 32;
                    *(t_2 as *mut i32).add(1) = 36;
                    *(t_2 as *mut i32).add(2) = 40;
                    *(t_2 as *mut i32).add(3) = 44;
                    *(t_2 as *mut i32).add(4) = 48;
                    let range_2 = initializer_list::<i32> { __begin: t_2 as *const i32, __size: 5 };
                    for spill_offset in rt::values(range_2.begin(), range_2.end()) {
                        LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTestTestBodyClosure::call(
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

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_ALIGN_FRAME_SIZE_AND_PATCH_PREPARE_STACK_FRAME_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_liftoff_frame_alignment_test_align_frame_size_and_patch_prepare_stack_frame_test_test_info() {
    *LIFTOFF_FRAME_ALIGNMENT_TEST_ALIGN_FRAME_SIZE_AND_PATCH_PREPARE_STACK_FRAME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlignFrameSizeAndPatchPrepareStackFrame".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                84,
            ),
            UniquePtrLiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest>>(TestFactoryImplVtable::<LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest>::new_liftoff_frame_alignment_test_align_frame_size_and_patch_prepare_stack_frame_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTestTestBodyClosure {
    pub this_: *mut LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest,
}

impl LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, feedback_vector_slot: bool, used_spill_offset: i32) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assm = LiftoffAssembler::construct(
                WithZoneMixinTestWithIsolate::zone((*this).this_ as *mut WithZoneMixinTestWithIsolate),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        MacroAssemblerBase::set_root_array_available(assm as *mut MacroAssemblerBase, false);
        rt::object!(
            safepoint_table_builder = SafepointTableBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                (*this).this_ as *mut WithZoneMixinTestWithIsolate
            ))
        );
        // Set up the fixed header slots below rbp the same way Liftoff does:
        // - Without feedback_vector_slot: enter_frame(StackFrame::WASM) pushes 2
        //   slots (frame type marker and instance data).
        // - With feedback_vector_slot: WasmLiftoffFrameSetup pushes 3 slots (frame
        //   type marker, instance data, and feedback vector), plus a zero into the
        //   4th slot (the OSR target slot at rbp - OSR_TARGET_OFFSET) when
        //   V8_X64_16BYTE_STACK_ALIGNMENT_BOOL is enabled.
        MacroAssembler::enter_frame(assm as *mut MacroAssembler, StackFrame::WASM);
        if feedback_vector_slot {
            MacroAssembler::push_immediate(assm as *mut MacroAssembler, Immediate::new(0));
        }
        let prepare_offset = LiftoffAssembler::prepare_stack_frame(assm);
        LiftoffAssembler::record_used_spill_offset(assm, used_spill_offset);
        LiftoffAssembler::align_frame_size(assm);
        LiftoffAssembler::patch_prepare_stack_frame(
            assm,
            prepare_offset,
            safepoint_table_builder,
            feedback_vector_slot,
            /* stack_param_slots= */ 0,
            /* stack_return_slots= */ 0,
        );
        Assembler::movq::<Register, Register>(assm as *mut Assembler, RAX, RBP);
        Assembler::subq_ps::<Register, Register>(assm as *mut Assembler, RAX, RSP);
        Assembler::movq::<Register, Register>(assm as *mut Assembler, RCX, RSP);
        Assembler::andq_register::<Immediate>(assm as *mut Assembler, RCX, Immediate::new(0xF));
        Assembler::shlq_register(assm as *mut Assembler, RCX, Immediate::new(32));
        Assembler::orq_register::<Register>(assm as *mut Assembler, RAX, RCX);
        MacroAssembler::leave_frame(assm as *mut MacroAssembler, StackFrame::WASM);
        Assembler::ret(assm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(
            assm as *mut Assembler,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                (*this).this_
                    as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut fn_ = <GeneratedCode_3<isize>>::from_buffer(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                (*this).this_
                    as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
            ),
            {
                let object = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object)
            },
        );
        let result = <GeneratedCode_3<isize>>::call(&raw mut fn_);
        let allocated_bytes_below_rbp = (result & 0xFFFFFFFF) as i32;
        expect_eq_3!(
            a,
            &raw const allocated_bytes_below_rbp,
            &LiftoffAssembler::get_total_frame_size(assm),
            c"allocated_bytes_below_rbp",
            c"assm.GetTotalFrameSize()",
            c"../../test/unittests/wasm/liftoff-register-unittests.cc"
        );
        let expected_bytes = round_up_x_i32(used_spill_offset, SYSTEM_POINTER_SIZE as isize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected_bytes".as_ptr(),
                c"assm.GetTotalFrameSize()".as_ptr(),
                &raw const expected_bytes,
                &LiftoffAssembler::get_total_frame_size(assm),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_FRAME_ALIGNMENT_TEST_ALIGN_FRAME_SIZE_AND_PATCH_PREPARE_STACK_FRAME_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTestVtable {
    pub destroy: unsafe fn(*mut LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest),
    pub delete: unsafe fn(*mut LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest),
    pub set_up: unsafe fn(*mut LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest),
    pub tear_down: unsafe fn(*mut LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest),
    pub test_body: unsafe fn(*mut LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest),
    pub setup: unsafe fn(
        *mut LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_ALIGN_FRAME_SIZE_AND_PATCH_PREPARE_STACK_FRAME_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTestVtable {
        destroy: LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest::destroy,
        delete: |p0| unsafe {
            LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_push_pop = LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestTestBodyClosure { this_: this };
        let gp0 = LiftoffRegister::new(RAX);
        let gp1 = LiftoffRegister::new(RCX);
        let gp2 = LiftoffRegister::new(RDX);
        let fp0 = LiftoffRegister::from_xmm_register(XMM0);
        LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestTestBodyClosure::call(
            &raw const check_push_pop,
            LiftoffRegList::with_regs::<LiftoffRegister>(gp0),
        );
        LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestTestBodyClosure::call(
            &raw const check_push_pop,
            LiftoffRegList::with_regs_3::<LiftoffRegister>(gp0, gp1),
        );
        LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestTestBodyClosure::call(
            &raw const check_push_pop,
            LiftoffRegList::with_regs_2::<LiftoffRegister>(gp0, gp1, gp2),
        );
        LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestTestBodyClosure::call(
            &raw const check_push_pop,
            LiftoffRegList::with_regs_3::<LiftoffRegister>(gp0, fp0),
        );
        LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestTestBodyClosure::call(
            &raw const check_push_pop,
            LiftoffRegList::with_regs_2::<LiftoffRegister>(gp0, gp1, fp0),
        );
    }
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_frame_alignment_test_push_and_pop_registers_alignment_test_test_info() {
    *LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PushAndPopRegistersAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                154,
            ),
            UniquePtrLiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest>,
                >(TestFactoryImplVtable::<
                    LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest,
                >::new_liftoff_frame_alignment_test_push_and_pop_registers_alignment_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestTestBodyClosure {
    pub this_: *mut LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest,
}

impl LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, regs: LiftoffRegList) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assm = LiftoffAssembler::construct(
                WithZoneMixinTestWithIsolate::zone((*this).this_ as *mut WithZoneMixinTestWithIsolate),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        MacroAssemblerBase::set_root_array_available(assm as *mut MacroAssemblerBase, false);
        rt::object!(
            safepoint_table_builder = SafepointTableBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                (*this).this_ as *mut WithZoneMixinTestWithIsolate
            ))
        );
        MacroAssembler::enter_frame(assm as *mut MacroAssembler, StackFrame::WASM);
        Assembler::movq::<Register, Register>(assm as *mut Assembler, R8, RSP);
        LiftoffAssembler::push_registers(assm, regs);
        rt::object!(
            SafepointTableBuilderSafepoint,
            safepoint = SafepointTableBuilder::define_safepoint(safepoint_table_builder, assm as *mut Assembler, 0)
        );
        LiftoffAssembler::record_spills_in_safepoint(assm, safepoint, regs, LiftoffRegList::new(), 0);
        // Measure how many bytes push_registers allocated on the stack and check
        // {rsp & 15 == 0} while registers are pushed.
        Assembler::movq::<Register, Register>(assm as *mut Assembler, R9, R8);
        Assembler::subq_ps::<Register, Register>(assm as *mut Assembler, R9, RSP);
        Assembler::movq::<Register, Register>(assm as *mut Assembler, R11, RSP);
        Assembler::andq_register::<Immediate>(assm as *mut Assembler, R11, Immediate::new(0xF));
        LiftoffAssembler::pop_registers(assm, regs);
        // Verify pop_registers restored rsp back to r8.
        Assembler::subq_ps::<Register, Register>(assm as *mut Assembler, R8, RSP);
        Assembler::shlq_register(assm as *mut Assembler, R8, Immediate::new(16));
        Assembler::orq_register::<Register>(assm as *mut Assembler, R8, R11);
        Assembler::shlq_register(assm as *mut Assembler, R8, Immediate::new(32));
        Assembler::orq_register::<Register>(assm as *mut Assembler, R9, R8);
        Assembler::movq::<Register, Register>(assm as *mut Assembler, RAX, R9);
        MacroAssembler::leave_frame(assm as *mut MacroAssembler, StackFrame::WASM);
        Assembler::ret(assm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(
            assm as *mut Assembler,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                (*this).this_
                    as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut fn_ = <GeneratedCode_3<isize>>::from_buffer(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                (*this).this_
                    as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
            ),
            {
                let object = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object)
            },
        );
        let result = <GeneratedCode_3<isize>>::call(&raw mut fn_);
        let pushed_bytes = (result & 0xFFFFFFFF) as i32;
        let leftover_bytes = (result >> 48) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"leftover_bytes".as_ptr(),
                &0,
                &raw const leftover_bytes,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let expected_gp_slots = regs.bitand(GP_CACHE_REG_LIST).get_num_regs_set() as i32;
        let expected_fp_bytes = (regs.bitand(FP_CACHE_REG_LIST).get_num_regs_set() as i32).wrapping_mul(SIMD128_SIZE);
        let expected_bytes = expected_gp_slots.wrapping_mul(SYSTEM_POINTER_SIZE).wrapping_add(expected_fp_bytes);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected_bytes".as_ptr(),
                c"pushed_bytes".as_ptr(),
                &raw const expected_bytes,
                &raw const pushed_bytes,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected_bytes / kSystemPointerSize".as_ptr(),
                c"assm.OolSpillCount()".as_ptr(),
                &(expected_bytes / SYSTEM_POINTER_SIZE),
                &LiftoffAssembler::ool_spill_count(assm),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

impl LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestVtable {
    pub destroy: unsafe fn(*mut LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest),
    pub delete: unsafe fn(*mut LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest),
    pub set_up: unsafe fn(*mut LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest),
    pub tear_down: unsafe fn(*mut LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest),
    pub test_body: unsafe fn(*mut LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest),
    pub setup:
        unsafe fn(*mut LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestVtable {
        destroy: LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest::destroy,
        delete: |p0| unsafe {
            LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([u32; 3]);
            *(&raw mut t as *mut u32) = 8;
            *(&raw mut t as *mut u32).add(1) = 16;
            *(&raw mut t as *mut u32).add(2) = 40;
            let range = initializer_list::<u32> { __begin: &raw mut t as *const u32, __size: 3 };
            for size in rt::values(range.begin(), range.end()) {
                rt::scoped!(
                    UniquePtrTestingAssemblerBuffer,
                    buffer = allocate_assembler_buffer(
                        AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                        std::ptr::null_mut::<rt::c_void>(),
                        JitPermission::MapAsJittable
                    )
                );
                rt::object!(
                    assm = LiftoffAssembler::construct(
                        WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                        TestingAssemblerBuffer::create_view(buffer.arrow())
                    )
                );
                MacroAssemblerBase::set_root_array_available(assm as *mut MacroAssemblerBase, false);
                MacroAssembler::enter_frame(assm as *mut MacroAssembler, StackFrame::WASM);
                Assembler::movq::<Register, Register>(assm as *mut Assembler, R8, RSP);
                LiftoffAssembler::allocate_stack_slot(assm, RCX, size);
                Assembler::movq::<Register, Register>(assm as *mut Assembler, RAX, R8);
                Assembler::subq_ps::<Register, Register>(assm as *mut Assembler, RAX, RSP);
                Assembler::movq::<Register, Register>(assm as *mut Assembler, R9, RSP);
                Assembler::andq_register::<Immediate>(assm as *mut Assembler, R9, Immediate::new(0xF));
                LiftoffAssembler::deallocate_stack_slot(assm, size);
                Assembler::subq_ps::<Register, Register>(assm as *mut Assembler, R8, RSP);
                Assembler::shlq_register(assm as *mut Assembler, R8, Immediate::new(16));
                Assembler::orq_register::<Register>(assm as *mut Assembler, R8, R9);
                Assembler::shlq_register(assm as *mut Assembler, R8, Immediate::new(32));
                Assembler::orq_register::<Register>(assm as *mut Assembler, RAX, R8);
                MacroAssembler::leave_frame(assm as *mut MacroAssembler, StackFrame::WASM);
                Assembler::ret(assm as *mut Assembler, 0);
                let mut desc = CodeDesc::new();
                Assembler::get_code_isolate(
                    assm as *mut Assembler,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    &raw mut desc,
                );
                TestingAssemblerBuffer::make_executable(buffer.arrow());
                let mut fn_ = <GeneratedCode_3<isize>>::from_buffer(
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >,
                    ),
                    {
                        let object = buffer.arrow() as *const TestingAssemblerBuffer;
                        TestingAssemblerBuffer::start(object)
                    },
                );
                let result = <GeneratedCode_3<isize>>::call(&raw mut fn_);
                let allocated_bytes = (result & 0xFFFFFFFF) as i32;
                let leftover_bytes = (result >> 48) as i32;
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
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
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                                253,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"static_cast<int32_t>(size)".as_ptr(),
                        c"allocated_bytes".as_ptr(),
                        &(size as i32),
                        &raw const allocated_bytes,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                                260,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_ALLOCATE_AND_DEALLOCATE_STACK_SLOT_ALIGNMENT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_liftoff_frame_alignment_test_allocate_and_deallocate_stack_slot_alignment_test_test_info() {
    *LIFTOFF_FRAME_ALIGNMENT_TEST_ALLOCATE_AND_DEALLOCATE_STACK_SLOT_ALIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateAndDeallocateStackSlotAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                222,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(),
                222,
            ),
            UniquePtrLiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest>>(TestFactoryImplVtable::<LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest>::new_liftoff_frame_alignment_test_allocate_and_deallocate_stack_slot_alignment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const LIFTOFF_FRAME_ALIGNMENT_TEST_ALLOCATE_AND_DEALLOCATE_STACK_SLOT_ALIGNMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTestVtable {
    pub destroy: unsafe fn(*mut LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest),
    pub delete: unsafe fn(*mut LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest),
    pub set_up: unsafe fn(*mut LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest),
    pub tear_down: unsafe fn(*mut LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest),
    pub test_body: unsafe fn(*mut LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest),
    pub setup: unsafe fn(
        *mut LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_ALLOCATE_AND_DEALLOCATE_STACK_SLOT_ALIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTestVtable {
        destroy: LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest::destroy,
        delete: |p0| unsafe {
            LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
