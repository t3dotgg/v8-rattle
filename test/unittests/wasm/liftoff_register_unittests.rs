// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/liftoff-register-unittests.cc

use std::ptr;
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
use crate::src::codegen::x64::assembler_x64::Immediate;
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{R11, R8, R9, RAX, RBP, RCX, RDX, RSP, Register, XMM0};
use crate::src::common::globals::{SIMD128_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::macros::round_up_value_i32;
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
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTest {
    pub base: Test,
}

rt::derives!(WasmRegisterTest, base: Test);

impl WasmRegisterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_REGISTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmRegisterTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest {
    pub base: WasmRegisterTest,
}

rt::derives!(WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest, base: WasmRegisterTest);

impl WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest {
    pub unsafe fn test_body(&self) {
        // GP reg selection criteria: an even and an odd register belonging to
        // separate adjacent pairs, and contained in kLiftoffAssemblerGpCacheRegs
        // for the given platform.
        let input = LiftoffRegList::with_regs_liftoff_register(
            LiftoffRegister::from_code(RegClass::GpReg, 1),
            LiftoffRegister::from_code(RegClass::GpReg, 2),
            LiftoffRegister::from_code(RegClass::FpReg, 1),
            LiftoffRegister::from_code(RegClass::FpReg, 4),
        );
        let expected = input.bitor(LiftoffRegList::with_regs_3(
            LiftoffRegister::from_code(RegClass::FpReg, 0),
            LiftoffRegister::from_code(RegClass::FpReg, 5),
        ));
        let actual = input.spread_set_bits_to_adjacent_fp_regs();
        expect_eq_2!(
            expected.p(),
            actual.p(),
            LiftoffRegList,
            LiftoffRegList,
            c"expected",
            c"actual",
            c"../../test/unittests/wasm/liftoff-register-unittests.cc",
            78
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"WasmRegisterTest".p(), rt::zeroed!(allocator<i8>))).0), c"SpreadSetBitsToAdjacentFpRegs".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), rt::zeroed!(allocator<i8>))).0), 48)).0), get_type_id_wasm_register_test(), SuiteApiResolver::<WasmRegisterTest>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), 48), SuiteApiResolver::<WasmRegisterTest>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), 48), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrWasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest>(TestFactoryImpl::<WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest>::new_wasm_register_test_spread_set_bits_to_adjacent_fp_regs_test())).0).release().cast())
    };
}

impl WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmRegisterTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_REGISTER_TEST_SPREAD_SET_BITS_TO_ADJACENT_FP_REGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { WasmRegisterTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: WasmRegisterTestSpreadSetBitsToAdjacentFpRegsTestVtable {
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
pub struct LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest, base: TestWithIsolateAndZone);

impl LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest {
    pub unsafe fn test_body(&self) {
        let check_frame_alignment = move |feedback_vector_slot: bool, used_spill_offset: i32| {
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
            rt::object!(assm = LiftoffAssembler::construct(self.zone(), buffer.create_view()));
            assm.cast::<MacroAssemblerBase>().set_root_array_available(false);
            rt::object!(safepoint_table_builder = SafepointTableBuilder::construct(self.zone()));
            // Set up the fixed header slots below rbp the same way Liftoff does:
            // - Without feedback_vector_slot: enter_frame(StackFrame::WASM) pushes 2
            //   slots (frame type marker and instance data).
            // - With feedback_vector_slot: WasmLiftoffFrameSetup pushes 3 slots (frame
            //   type marker, instance data, and feedback vector), plus a zero into the
            //   4th slot (the OSR target slot at rbp - OSR_TARGET_OFFSET) when
            //   V8_X64_16BYTE_STACK_ALIGNMENT_BOOL is enabled.
            assm.cast::<MacroAssembler>().enter_frame(StackFrame::WASM);
            if feedback_vector_slot {
                assm.cast::<MacroAssembler>().push_immediate(Immediate::new(0));
            }
            let prepare_offset = assm.prepare_stack_frame();
            assm.record_used_spill_offset(used_spill_offset);
            assm.align_frame_size();
            assm.patch_prepare_stack_frame(
                prepare_offset,
                safepoint_table_builder,
                feedback_vector_slot,
                /* stack_param_slots= */ 0,
                /* stack_return_slots= */ 0,
            );
            assm.movq::<Register, Register>(RAX, RBP);
            assm.subq_ps::<Register, Register>(RAX, RSP);
            assm.movq::<Register, Register>(RCX, RSP);
            assm.andq_register::<Immediate>(RCX, Immediate::new(0xF));
            assm.shlq_register(RCX, Immediate::new(32));
            assm.orq_register::<Register>(RAX, RCX);
            assm.cast::<MacroAssembler>().leave_frame(StackFrame::WASM);
            assm.ret(0);
            let mut desc = CodeDesc::new();
            assm.get_code_isolate(InternalTestWithIsolate::isolate(self), desc.p());
            buffer.make_executable();
            let mut fn_ = GeneratedCode::<unsafe fn() -> isize>::from_buffer_isolate_isize(
                InternalTestWithIsolate::isolate(self).raw(),
                buffer.start().raw(),
            );
            let result = GeneratedCode::<unsafe fn() -> isize>::call_isize(fn_.p().raw());
            let allocated_bytes_below_rbp = (result & 0xFFFFFFFF) as i32;
            expect_eq!(
                allocated_bytes_below_rbp.p(),
                Ptr::to(&mut assm.get_total_frame_size()),
                i32,
                i32,
                c"allocated_bytes_below_rbp",
                c"assm.GetTotalFrameSize()",
                c"../../test/unittests/wasm/liftoff-register-unittests.cc",
                132
            );
            let expected_bytes = round_up_value_i32(used_spill_offset, SYSTEM_POINTER_SIZE as isize);
            expect_eq_2!(
                expected_bytes.p(),
                Ptr::to(&mut assm.get_total_frame_size()),
                i32,
                i32,
                c"expected_bytes",
                c"assm.GetTotalFrameSize()",
                c"../../test/unittests/wasm/liftoff-register-unittests.cc",
                140
            );
        };
        // Test spill offsets spanning even, odd, and sub-slot (4-byte) boundaries:
        // 32 bytes (4 slots), 36 bytes (4.5 slots), 40 bytes (5 slots, odd),
        // 44 bytes (5.5 slots), 48 bytes (6 slots, even).
        let mut t = rt::room!([bool; 2]);
        *t.p().cast::<bool>().m() = false;
        *t.p().cast::<bool>().add(1).m() = true;
        let range = initializer_list::<bool>::of(t.p().raw());
        for feedback_vector_slot in rt::values(range.begin(), range.end()) {
            rt::local!(t_2, [i32; 5]);
            *t_2.cast::<i32>().m() = 32;
            *t_2.cast::<i32>().add(1).m() = 36;
            *t_2.cast::<i32>().add(2).m() = 40;
            *t_2.cast::<i32>().add(3).m() = 44;
            *t_2.cast::<i32>().add(4).m() = 48;
            let range_2 = initializer_list::<i32>::of(t_2.raw());
            for spill_offset in rt::values(range_2.begin(), range_2.end()) {
                check_frame_alignment(feedback_vector_slot, spill_offset);
            }
        }
    }
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_ALIGN_FRAME_SIZE_AND_PATCH_PREPARE_STACK_FRAME_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_liftoff_frame_alignment_test_align_frame_size_and_patch_prepare_stack_frame_test_test_info() {
    *LIFTOFF_FRAME_ALIGNMENT_TEST_ALIGN_FRAME_SIZE_AND_PATCH_PREPARE_STACK_FRAME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffFrameAlignmentTest".p(), rt::zeroed!(allocator<i8>))).0), c"AlignFrameSizeAndPatchPrepareStackFrame".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), rt::zeroed!(allocator<i8>))).0), 84)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), 84), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), 84), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest>(TestFactoryImpl::<LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest>::new_liftoff_frame_alignment_test_align_frame_size_and_patch_prepare_stack_frame_test())).0).release().cast())
    };
}

impl LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LIFTOFF_FRAME_ALIGNMENT_TEST_ALIGN_FRAME_SIZE_AND_PATCH_PREPARE_STACK_FRAME_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffFrameAlignmentTestAlignFrameSizeAndPatchPrepareStackFrameTestVtable {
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
pub struct LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest, base: TestWithIsolateAndZone);

impl LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest {
    pub unsafe fn test_body(&self) {
        let check_push_pop = move |regs: LiftoffRegList| {
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
            rt::object!(assm = LiftoffAssembler::construct(self.zone(), buffer.create_view()));
            assm.cast::<MacroAssemblerBase>().set_root_array_available(false);
            rt::object!(safepoint_table_builder = SafepointTableBuilder::construct(self.zone()));
            assm.cast::<MacroAssembler>().enter_frame(StackFrame::WASM);
            assm.movq::<Register, Register>(R8, RSP);
            assm.push_registers(regs);
            rt::object!(
                SafepointTableBuilderSafepoint,
                safepoint = safepoint_table_builder.define_safepoint(assm.cast(), 0)
            );
            assm.record_spills_in_safepoint(safepoint, regs, LiftoffRegList::new(), 0);
            // Measure how many bytes push_registers allocated on the stack and check
            // {rsp & 15 == 0} while registers are pushed.
            assm.movq::<Register, Register>(R9, R8);
            assm.subq_ps::<Register, Register>(R9, RSP);
            assm.movq::<Register, Register>(R11, RSP);
            assm.andq_register::<Immediate>(R11, Immediate::new(0xF));
            assm.pop_registers(regs);
            // Verify pop_registers restored rsp back to r8.
            assm.subq_ps::<Register, Register>(R8, RSP);
            assm.shlq_register(R8, Immediate::new(16));
            assm.orq_register::<Register>(R8, R11);
            assm.shlq_register(R8, Immediate::new(32));
            assm.orq_register::<Register>(R9, R8);
            assm.movq::<Register, Register>(RAX, R9);
            assm.cast::<MacroAssembler>().leave_frame(StackFrame::WASM);
            assm.ret(0);
            let mut desc = CodeDesc::new();
            assm.get_code_isolate(InternalTestWithIsolate::isolate(self), desc.p());
            buffer.make_executable();
            let mut fn_ = GeneratedCode::<unsafe fn() -> isize>::from_buffer_isolate_isize(
                InternalTestWithIsolate::isolate(self).raw(),
                buffer.start().raw(),
            );
            let result = GeneratedCode::<unsafe fn() -> isize>::call_isize(fn_.p().raw());
            let pushed_bytes = (result & 0xFFFFFFFF) as i32;
            let leftover_bytes = (result >> 48) as i32;
            expect_eq!(
                Ptr::to(&mut 0),
                leftover_bytes.p(),
                i32,
                i32,
                c"0",
                c"leftover_bytes",
                c"../../test/unittests/wasm/liftoff-register-unittests.cc",
                193
            );
            let expected_gp_slots = regs.bitand(GP_CACHE_REG_LIST).get_num_regs_set() as i32;
            let expected_fp_bytes =
                (regs.bitand(FP_CACHE_REG_LIST).get_num_regs_set() as i32).wrapping_mul(SIMD128_SIZE);
            let expected_bytes = expected_gp_slots.wrapping_mul(SYSTEM_POINTER_SIZE).wrapping_add(expected_fp_bytes);
            expect_eq!(
                expected_bytes.p(),
                pushed_bytes.p(),
                i32,
                i32,
                c"expected_bytes",
                c"pushed_bytes",
                c"../../test/unittests/wasm/liftoff-register-unittests.cc",
                202
            );
            expect_eq_2!(
                Ptr::to(&mut (expected_bytes / SYSTEM_POINTER_SIZE)),
                Ptr::to(&mut assm.ool_spill_count()),
                i32,
                i32,
                c"expected_bytes / kSystemPointerSize",
                c"assm.OolSpillCount()",
                c"../../test/unittests/wasm/liftoff-register-unittests.cc",
                203
            );
        };
        let gp0 = LiftoffRegister::new(RAX);
        let gp1 = LiftoffRegister::new(RCX);
        let gp2 = LiftoffRegister::new(RDX);
        let fp0 = LiftoffRegister::from_xmm_register(XMM0);
        check_push_pop(LiftoffRegList::with_regs(gp0));
        check_push_pop(LiftoffRegList::with_regs_3(gp0, gp1));
        check_push_pop(LiftoffRegList::with_regs_2(gp0, gp1, gp2));
        check_push_pop(LiftoffRegList::with_regs_3(gp0, fp0));
        check_push_pop(LiftoffRegList::with_regs_2(gp0, gp1, fp0));
    }
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_liftoff_frame_alignment_test_push_and_pop_registers_alignment_test_test_info() {
    *LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffFrameAlignmentTest".p(), rt::zeroed!(allocator<i8>))).0), c"PushAndPopRegistersAlignment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), rt::zeroed!(allocator<i8>))).0), 154)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), 154), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), 154), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest>(TestFactoryImpl::<LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest>::new_liftoff_frame_alignment_test_push_and_pop_registers_alignment_test())).0).release().cast())
    };
}

impl LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_FRAME_ALIGNMENT_TEST_PUSH_AND_POP_REGISTERS_ALIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffFrameAlignmentTestPushAndPopRegistersAlignmentTestVtable {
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
pub struct LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest, base: TestWithIsolateAndZone);

impl LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest {
    pub unsafe fn test_body(&self) {
        let mut t = rt::room!([u32; 3]);
        *t.p().cast::<u32>().m() = 8;
        *t.p().cast::<u32>().add(1).m() = 16;
        *t.p().cast::<u32>().add(2).m() = 40;
        let range = initializer_list::<u32>::of(t.p().raw());
        for size in rt::values(range.begin(), range.end()) {
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
            rt::object!(assm = LiftoffAssembler::construct(self.zone(), buffer.create_view()));
            assm.cast::<MacroAssemblerBase>().set_root_array_available(false);
            assm.cast::<MacroAssembler>().enter_frame(StackFrame::WASM);
            assm.movq::<Register, Register>(R8, RSP);
            assm.allocate_stack_slot(RCX, size);
            assm.movq::<Register, Register>(RAX, R8);
            assm.subq_ps::<Register, Register>(RAX, RSP);
            assm.movq::<Register, Register>(R9, RSP);
            assm.andq_register::<Immediate>(R9, Immediate::new(0xF));
            assm.deallocate_stack_slot(size);
            assm.subq_ps::<Register, Register>(R8, RSP);
            assm.shlq_register(R8, Immediate::new(16));
            assm.orq_register::<Register>(R8, R9);
            assm.shlq_register(R8, Immediate::new(32));
            assm.orq_register::<Register>(RAX, R8);
            assm.cast::<MacroAssembler>().leave_frame(StackFrame::WASM);
            assm.ret(0);
            let mut desc = CodeDesc::new();
            assm.get_code_isolate(InternalTestWithIsolate::isolate(self), desc.p());
            buffer.make_executable();
            let mut fn_ = GeneratedCode::<unsafe fn() -> isize>::from_buffer_isolate_isize(
                InternalTestWithIsolate::isolate(self).raw(),
                buffer.start().raw(),
            );
            let result = GeneratedCode::<unsafe fn() -> isize>::call_isize(fn_.p().raw());
            let allocated_bytes = (result & 0xFFFFFFFF) as i32;
            let leftover_bytes = (result >> 48) as i32;
            expect_eq!(
                Ptr::to(&mut 0),
                leftover_bytes.p(),
                i32,
                i32,
                c"0",
                c"leftover_bytes",
                c"../../test/unittests/wasm/liftoff-register-unittests.cc",
                253
            );
            expect_eq_2!(
                Ptr::to(&mut (size as i32)),
                allocated_bytes.p(),
                i32,
                i32,
                c"static_cast<int32_t>(size)",
                c"allocated_bytes",
                c"../../test/unittests/wasm/liftoff-register-unittests.cc",
                260
            );
        }
    }
}

pub static LIFTOFF_FRAME_ALIGNMENT_TEST_ALLOCATE_AND_DEALLOCATE_STACK_SLOT_ALIGNMENT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_liftoff_frame_alignment_test_allocate_and_deallocate_stack_slot_alignment_test_test_info() {
    *LIFTOFF_FRAME_ALIGNMENT_TEST_ALLOCATE_AND_DEALLOCATE_STACK_SLOT_ALIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LiftoffFrameAlignmentTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateAndDeallocateStackSlotAlignment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), rt::zeroed!(allocator<i8>))).0), 222)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), 222), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/liftoff-register-unittests.cc".p(), 222), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest>(TestFactoryImpl::<LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest>::new_liftoff_frame_alignment_test_allocate_and_deallocate_stack_slot_alignment_test())).0).release().cast())
    };
}

impl LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LIFTOFF_FRAME_ALIGNMENT_TEST_ALLOCATE_AND_DEALLOCATE_STACK_SLOT_ALIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: LiftoffFrameAlignmentTestAllocateAndDeallocateStackSlotAlignmentTestVtable {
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
