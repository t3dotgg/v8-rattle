// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-register-unittests.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrLiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest,
    UniquePtrLiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest,
    UniquePtrLiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest,
    UniquePtrWasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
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
use crate::src::execution::simulator::GeneratedCode;
use crate::src::utils::allocation::JitPermission;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffAssembler;
use crate::src::wasm::baseline::liftoff_register::{
    FP_CACHE_REG_LIST, GP_CACHE_REG_LIST, LiftoffRegList, LiftoffRegister, RegClass,
};
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_isolate_and_zone, get_type_id_wasm_register_test,
};
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
        (*this).base.vptr = rt::table!(WASM_REGISTER_TEST_VTABLE);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"WasmRegisterTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SpreadSetBitsToAdjacentFpRegs".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 48)).0, get_type_id_wasm_register_test(), SuiteApiResolver::<WasmRegisterTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), 48), SuiteApiResolver::<WasmRegisterTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), 48), UniquePtrWasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest>, UniquePtrWasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest>(TestFactoryImpl::<WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest>::new_wasm_register_test_spread_set_bits_to_adjacent_fp_regs_test())).0) as *mut TestFactoryBase)
    };
}

impl WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmRegisterTest::construct(this as *mut WasmRegisterTest);
        (*this).base.base.vptr = rt::table!(WASM_REGISTER_TEST_SPREAD_SET_BITS_TO_ADJACENT_FP_REGS_TEST_VTABLE);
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
    pub base: TestWithIsolateAndZone,
}

impl LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_frame_alignment = move |feedback_vector_slot: bool, used_spill_offset: i32| {
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, std::ptr::null_mut::<rt::c_void>(), JitPermission::MapAsJittable));
            rt::object!(
                assm = LiftoffAssembler::construct(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    TestingAssemblerBuffer::create_view(buffer.arrow())
                )
            );
            MacroAssemblerBase::set_root_array_available(assm as *mut MacroAssemblerBase, false);
            rt::object!(
                safepoint_table_builder =
                    SafepointTableBuilder::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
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
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                &raw mut desc,
            );
            TestingAssemblerBuffer::make_executable(buffer.arrow());
            let mut fn_ = GeneratedCode::<unsafe fn() -> isize>::from_buffer_isolate_isize(
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                TestingAssemblerBuffer::start(buffer.arrow()),
            );
            let result = GeneratedCode::<unsafe fn() -> isize>::call_isize(&raw mut fn_);
            let allocated_bytes_below_rbp = (result & 0xFFFFFFFF) as i32;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"allocated_bytes_below_rbp".as_ptr(),
                    c"assm.GetTotalFrameSize()".as_ptr(),
                    &raw const allocated_bytes_below_rbp,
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
                            132,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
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
        };
        // Test spill offsets spanning even, odd, and sub-slot (4-byte) boundaries:
        // 32 bytes (4 slots), 36 bytes (4.5 slots), 40 bytes (5 slots, odd),
        // 44 bytes (5.5 slots), 48 bytes (6 slots, even).
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t);
            for feedback_vector_slot in rt::values(range.begin(), range.end()) {
                {
                    rt::local!(t_2, [i32; 5]);
                    *(t_2 as *mut i32) = 32;
                    *(t_2 as *mut i32).add(1) = 36;
                    *(t_2 as *mut i32).add(2) = 40;
                    *(t_2 as *mut i32).add(3) = 44;
                    *(t_2 as *mut i32).add(4) = 48;
                    let range_2 = initializer_list::<i32>::of(t_2);
                    for spill_offset in rt::values(range_2.begin(), range_2.end()) {
                        check_frame_alignment(feedback_vector_slot, spill_offset);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AlignFrameSizeAndPatchPrepareStackFrame".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 84)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), 84), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), 84), UniquePtrLiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest>, UniquePtrLiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest>(TestFactoryImpl::<LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest>::new_liftoff_frame_alignment_test_align_frame_size_and_patch_prepare_stack_frame_test())).0) as *mut TestFactoryBase)
    };
}

impl LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(LIFTOFF_FRAME_ALIGNMENT_TEST_ALIGN_FRAME_SIZE_AND_PATCH_PREPARE_STACK_FRAME_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_push_pop = move |regs: LiftoffRegList| {
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, std::ptr::null_mut::<rt::c_void>(), JitPermission::MapAsJittable));
            rt::object!(
                assm = LiftoffAssembler::construct(
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    TestingAssemblerBuffer::create_view(buffer.arrow())
                )
            );
            MacroAssemblerBase::set_root_array_available(assm as *mut MacroAssemblerBase, false);
            rt::object!(
                safepoint_table_builder =
                    SafepointTableBuilder::construct(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone))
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
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                &raw mut desc,
            );
            TestingAssemblerBuffer::make_executable(buffer.arrow());
            let mut fn_ = GeneratedCode::<unsafe fn() -> isize>::from_buffer_isolate_isize(
                InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                TestingAssemblerBuffer::start(buffer.arrow()),
            );
            let result = GeneratedCode::<unsafe fn() -> isize>::call_isize(&raw mut fn_);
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
            let expected_fp_bytes =
                (regs.bitand(FP_CACHE_REG_LIST).get_num_regs_set() as i32).wrapping_mul(SIMD128_SIZE);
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
        };
        let gp0 = LiftoffRegister::new(RAX);
        let gp1 = LiftoffRegister::new(RCX);
        let gp2 = LiftoffRegister::new(RDX);
        let fp0 = LiftoffRegister::from_xmm_register(XMM0);
        check_push_pop(LiftoffRegList::with_regs::<LiftoffRegister>(gp0));
        check_push_pop(LiftoffRegList::with_regs_3::<LiftoffRegister>(gp0, gp1));
        check_push_pop(LiftoffRegList::with_regs_2::<LiftoffRegister>(gp0, gp1, gp2));
        check_push_pop(LiftoffRegList::with_regs_3::<LiftoffRegister>(gp0, fp0));
        check_push_pop(LiftoffRegList::with_regs_2::<LiftoffRegister>(gp0, gp1, fp0));
    }
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_frame_alignment_test_push_and_pop_registers_alignment_test_test_info() {
    *LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PushAndPopRegistersAlignment".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 154)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), 154), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), 154), UniquePtrLiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest>, UniquePtrLiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest>(TestFactoryImpl::<LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest>::new_liftoff_frame_alignment_test_push_and_pop_registers_alignment_test())).0) as *mut TestFactoryBase)
    };
}

impl LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    pub base: TestWithIsolateAndZone,
}

impl LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut t = rt::room!([u32; 3]);
            *(&raw mut t as *mut u32) = 8;
            *(&raw mut t as *mut u32).add(1) = 16;
            *(&raw mut t as *mut u32).add(2) = 40;
            let range = initializer_list::<u32>::of(&raw mut t);
            for size in rt::values(range.begin(), range.end()) {
                rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, std::ptr::null_mut::<rt::c_void>(), JitPermission::MapAsJittable));
                rt::object!(
                    assm = LiftoffAssembler::construct(
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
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
                    InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                    &raw mut desc,
                );
                TestingAssemblerBuffer::make_executable(buffer.arrow());
                let mut fn_ = GeneratedCode::<unsafe fn() -> isize>::from_buffer_isolate_isize(
                    InternalTestWithIsolate::isolate(this as *const InternalTestWithIsolate),
                    TestingAssemblerBuffer::start(buffer.arrow()),
                );
                let result = GeneratedCode::<unsafe fn() -> isize>::call_isize(&raw mut fn_);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LiftoffFrameAlignmentTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AllocateAndDeallocateStackSlotAlignment".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 222)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), 222), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".as_ptr(), 222), UniquePtrLiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest>, UniquePtrLiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest>(TestFactoryImpl::<LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest>::new_liftoff_frame_alignment_test_allocate_and_deallocate_stack_slot_alignment_test())).0) as *mut TestFactoryBase)
    };
}

impl LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(LIFTOFF_FRAME_ALIGNMENT_TEST_ALLOCATE_AND_DEALLOCATE_STACK_SLOT_ALIGNMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
