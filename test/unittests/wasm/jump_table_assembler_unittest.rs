// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/jump-table-assembler-unittest.cc

use crate::include::v8_internal::{KB, MB, kNullAddress};
use crate::include::v8_platform::PageAllocator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_491f};
use crate::lib::__vector::vector::{vector_8ec1, vector_ElementOfImplCorpusType};
use crate::lib::bitset::bitset_16383;
use crate::lib::list::{__Cr_op_ne_T_T_62e59, __list_iterator, list_JumpTablePatcher, list_JumpTableRunner};
use crate::lib::string::basic_string;
use crate::lib::variant::variant_Zone_ptr_AccountingAllocator_ptr;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::{AssemblerOptions, ExternalAssemblerBuffer, builtin_call_jump_mode};
use crate::src::codegen::flush_instruction_cache::FlushInstructionCache;
use crate::src::codegen::label::Label;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate, Operand, not_zero};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::kReturnRegister0;
use crate::src::common::code_memory_access::{RwxMemoryWriteScopeForTesting, WritableJumpTablePair};
use crate::src::common::globals::kDefaultMaxWasmCodeSpaceSizeMb;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::internal_GeneratedCode_f6563;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::allocation::{GetPlatformPageAllocator, SetPermissions, jit_permission};
use crate::src::utils::utils::ZapCode;
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::test_::common::assembler_tester::{AllocateAssemblerBuffer, TestingAssemblerBuffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_29ef;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_5e54, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static global_stop_bit: rt::Global<i32> = rt::Global::new(0);

pub const kJumpTableSlotCount: i32 = 128;

pub const kJumpTableSize: u32 = 1024;

/// This must be a safe commit page size so we pick the largest OS page size that
/// V8 is known to support. Arm64 linux can support up to 64k at runtime.
pub const kThunkBufferSize: usize = (64 * KB) as usize;

/// We need the branches (from CompileJumpTableThunk) to be within near-call
/// range of the jump table slots. The address hint to AllocateAssemblerBuffer
/// is not reliable enough to guarantee that we can always achieve this with
/// separate allocations, so we generate all code in a single
/// kMaxCodeMemory-sized chunk.
pub const kAssemblerBufferSize: usize = kDefaultMaxWasmCodeSpaceSizeMb as usize * MB as usize;

pub const kAvailableBufferSlots: u32 = ((kAssemblerBufferSize - kJumpTableSize as usize) / kThunkBufferSize) as u32;

pub const kBufferSlotStartOffset: u32 = 65536;

pub unsafe fn AllocateJumpTableThunk(
    isolate: *mut Isolate,
    jump_target: usize,
    thunk_slot_buffer: *mut u8,
    used_slots: *mut bitset_16383,
    thunk_buffers: *mut vector_8ec1,
) -> usize {
    // To guarantee that the branch range lies within the near-call range,
    // generate the thunk in the same (kMaxWasmCodeSpaceSize-sized) buffer as the
    // jump_target itself.
    //
    // Allocate a slot that we haven't already used. This is necessary because
    // each test iteration expects to generate two unique addresses and we leave
    // each slot executable (and not writable).
    let rng = Isolate::random_number_generator(isolate);
    // Ensure a chance of completion without too much thrashing.
    let mut buffer_index: i32 = 0;
    loop {
        buffer_index = RandomNumberGenerator::NextInt_i32(rng, kAvailableBufferSlots as i32);
        if !bitset_16383::test(used_slots, buffer_index as usize) {
            break;
        }
    }
    bitset_16383::set_usize(used_slots, buffer_index as usize, true);
    thunk_slot_buffer.add((buffer_index as usize).wrapping_mul(kThunkBufferSize)) as usize
}

pub unsafe fn CompileJumpTableThunk(isolate: *mut Isolate, thunk: usize, jump_target: usize) {
    rt::local!(write_scope, RwxMemoryWriteScopeForTesting);
    RwxMemoryWriteScopeForTesting::ctor(write_scope);
    let _write_scope = rt::guard(write_scope);
    rt::local!(masm, MacroAssembler);
    MacroAssembler::ctor_variant_Zone_ptr_AccountingAllocator_ptr_Assemb(
        masm,
        variant_Zone_ptr_AccountingAllocator_ptr::__Cr_new_T_1199_7e8d7(Isolate::allocator(isolate)),
        AssemblerOptions {
            record_reloc_info_for_serialization: true,
            enable_root_relative_access: false,
            enable_simulator_code: false,
            isolate_independent_code: false,
            builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
            use_pc_relative_calls_and_jumps_for_mksnapshot: false,
            generating_embedded_builtin: false,
            code_range_base: 0,
            collect_win64_unwind_info: false,
            emit_code_comments: FlagValues::code_comments.to_bool(),
            is_wasm: false,
        },
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
        ExternalAssemblerBuffer(thunk as *mut rt::c_void, kThunkBufferSize as i32),
    );
    let _masm = rt::guard(masm);
    let mut exit = Label::new();
    let scratch = kReturnRegister0;
    let stop_bit_address = global_stop_bit.p() as usize;
    MacroAssembler::Move_Register_usize_Mode(masm, scratch, stop_bit_address, RelocInfo::NO_INFO);
    Assembler::testl_Operand_Immediate(
        masm as *mut Assembler,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, scratch, 0);
            *v_1
        },
        Immediate::new(1),
    );
    Assembler::j_Label_ptr(masm as *mut Assembler, not_zero, &raw mut exit, Label::kFar);
    MacroAssembler::Jump_usize_Mode(masm, jump_target, RelocInfo::NO_INFO);
    Assembler::bind(masm as *mut Assembler, &raw mut exit);
    MacroAssembler::Ret(masm);
    FlushInstructionCache(thunk, kThunkBufferSize);
    // MacOS on arm64 refuses {mprotect} calls to toggle permissions of RWX
    // memory. Simply do nothing here, as the space will by default be executable
    // and non-writable for the JumpTableRunner.

    rt::check!(
        SetPermissions(GetPlatformPageAllocator(), thunk, kThunkBufferSize, PageAllocator::kReadExecute),
        V8_Fatal,
        c"SetPermissions(GetPlatformPageAllocator(), thunk, kThunkBufferSize, v8::PageAllocator::kReadExecute)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableRunner {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    pub slot_address_: usize,
    pub runner_id_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableRunner_vtable {
    pub destroy: unsafe fn(*mut JumpTableRunner),
    pub delete: unsafe fn(*mut JumpTableRunner),
    pub Run: unsafe fn(*mut JumpTableRunner),
    pub NotifyStartedAndDispatch: unsafe fn(*mut JumpTableRunner),
    pub Dispatch: unsafe fn(*mut JumpTableRunner),
}

pub static JumpTableRunner_VTABLE: rt::Const<(rt::VTable<JumpTableRunner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpTableRunner_vtable {
        destroy: JumpTableRunner::dtor,
        delete: |p0| unsafe {
            JumpTableRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: JumpTableRunner::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl JumpTableRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, slot_address: usize, runner_id: i32) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"JumpTableRunner".as_ptr(), 0));
        (*this).base.vptr = &raw const JumpTableRunner_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).slot_address_ = slot_address;
        (*this).runner_id_ = runner_id;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_Call_b2755(
            &mut internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_FromAddress_Isolate_ptr_usize_d2185(
                (*this).isolate_,
                (*this).slot_address_,
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTablePatcher {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    pub slot_start_: usize,
    pub slot_index_: u32,
    pub thunks_: [usize; 2],
    pub jump_table_mutex_: *mut Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTablePatcher_vtable {
    pub destroy: unsafe fn(*mut JumpTablePatcher),
    pub delete: unsafe fn(*mut JumpTablePatcher),
    pub Run: unsafe fn(*mut JumpTablePatcher),
    pub NotifyStartedAndDispatch: unsafe fn(*mut JumpTablePatcher),
    pub Dispatch: unsafe fn(*mut JumpTablePatcher),
}

pub static JumpTablePatcher_VTABLE: rt::Const<(rt::VTable<JumpTablePatcher_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpTablePatcher_vtable {
        destroy: JumpTablePatcher::dtor,
        delete: |p0| unsafe {
            JumpTablePatcher::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: JumpTablePatcher::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl JumpTablePatcher {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        slot_start: usize,
        slot_index: u32,
        thunk1: usize,
        thunk2: usize,
        jump_table_mutex: *mut Mutex,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"JumpTablePatcher".as_ptr(), 0));
        (*this).base.vptr = &raw const JumpTablePatcher_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).slot_start_ = slot_start;
        (*this).slot_index_ = slot_index;
        (*this).thunks_ = [thunk1, thunk2];
        (*this).jump_table_mutex_ = jump_table_mutex;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let slot_address =
            (*this).slot_start_.wrapping_add(JumpTableAssembler::JumpSlotIndexToOffset((*this).slot_index_) as usize);
        // First, emit code to the two thunks.
        for thunk in rt::values_in(&raw const (*this).thunks_) {
            CompileJumpTableThunk((*this).isolate_, thunk, slot_address);
        }
        // Then, repeatedly patch the jump table to jump to one of the two thunks.
        rt::local!(jump_table_pair, WritableJumpTablePair);
        WritableJumpTablePair::ForTesting(
            jump_table_pair,
            (*this).slot_start_,
            JumpTableAssembler::JumpSlotIndexToOffset((*this).slot_index_.wrapping_add(1)) as usize,
            (*this).slot_start_,
            JumpTableAssembler::JumpSlotIndexToOffset((*this).slot_index_.wrapping_add(1)) as usize,
        );
        let _jump_table_pair = rt::guard(jump_table_pair);
        let kNumberOfPatchIterations: i32 = 64;
        for i in 0..kNumberOfPatchIterations {
            let _jump_table_guard = rt::scoped(LockGuard::<Mutex>::new((*this).jump_table_mutex_));
            let slot_addr = (*this)
                .slot_start_
                .wrapping_add(JumpTableAssembler::JumpSlotIndexToOffset((*this).slot_index_) as usize);
            JumpTableAssembler::PatchJumpTableSlot(
                jump_table_pair,
                slot_addr,
                kNullAddress,
                *(&raw mut (*this).thunks_ as *mut usize).offset((i % 2) as isize),
            );
        }
    }
}

/// This test is intended to stress concurrent patching of jump-table slots. It
/// uses the following setup:
///   1) Picks a particular slot of the jump-table. Slots are iterated over to
///      ensure multiple entries (at different offset alignments) are tested.
///   2) Starts multiple runners that spin through the above slot. The runners
///      use thunk code that will jump to the same jump-table slot repeatedly
///      until the {global_stop_bit} indicates a test-end condition.
///   3) Start a patcher that repeatedly patches the jump-table slot back and
///      forth between two thunk. If there is a race then chances are high that
///      one of the runners is currently executing the jump-table slot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableAssemblerTest_JumpTablePatchingStress_Test {
    pub base: WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableAssemblerTest_JumpTablePatchingStress_Test_vtable {
    pub destroy: unsafe fn(*mut JumpTableAssemblerTest_JumpTablePatchingStress_Test),
    pub delete: unsafe fn(*mut JumpTableAssemblerTest_JumpTablePatchingStress_Test),
    pub SetUp: unsafe fn(*mut JumpTableAssemblerTest_JumpTablePatchingStress_Test),
    pub TearDown: unsafe fn(*mut JumpTableAssemblerTest_JumpTablePatchingStress_Test),
    pub TestBody: unsafe fn(*mut JumpTableAssemblerTest_JumpTablePatchingStress_Test),
    pub Setup:
        unsafe fn(*mut JumpTableAssemblerTest_JumpTablePatchingStress_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpTableAssemblerTest_JumpTablePatchingStress_Test_VTABLE: rt::Const<(
    rt::VTable<JumpTableAssemblerTest_JumpTablePatchingStress_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpTableAssemblerTest_JumpTablePatchingStress_Test_vtable {
        destroy: JumpTableAssemblerTest_JumpTablePatchingStress_Test::dtor,
        delete: |p0| unsafe {
            JumpTableAssemblerTest_JumpTablePatchingStress_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpTableAssemblerTest_JumpTablePatchingStress_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpTableAssemblerTest_JumpTablePatchingStress_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_ctor_d0668(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpTableAssemblerTest_JumpTablePatchingStress_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test is intended to stress concurrent patching of jump-table slots. It
        // uses the following setup:
        //   1) Picks a particular slot of the jump-table. Slots are iterated over to
        //      ensure multiple entries (at different offset alignments) are tested.
        //   2) Starts multiple runners that spin through the above slot. The runners
        //      use thunk code that will jump to the same jump-table slot repeatedly
        //      until the {global_stop_bit} indicates a test-end condition.
        //   3) Start a patcher that repeatedly patches the jump-table slot back and
        //      forth between two thunk. If there is a race then chances are high that
        //      one of the runners is currently executing the jump-table slot.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumberOfRunnerThreads: i32 = 5;
        let kNumberOfPatcherThreads: i32 = 3;
        const { assert!(kAssemblerBufferSize >= kJumpTableSize as usize) };
        let mut buffer = AllocateAssemblerBuffer(
            kAssemblerBufferSize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
        let thunk_slot_buffer: *mut u8 = TestingAssemblerBuffer::start(this_1).offset(kBufferSlotStartOffset as isize);
        rt::local!(used_thunk_slots, bitset_16383);
        bitset_16383::__Cr_ctor_3823c(used_thunk_slots);
        TestingAssemblerBuffer::MakeWritableAndExecutable(buffer.op_arrow());
        // Iterate through jump-table slots to hammer at different alignments within
        // the jump-table, thereby increasing stress for variable-length ISAs.
        let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
        let mut slot_start = TestingAssemblerBuffer::start(this_2) as usize;
        let mut slot: i32 = 0;
        while slot < kJumpTableSlotCount {
            {
                let slot_offset = JumpTableAssembler::JumpSlotIndexToOffset(slot as u32);
                let mut thunk_buffers = vector_8ec1::new();
                let _thunk_buffers = rt::guard(&raw mut thunk_buffers);
                let mut patcher_thunks = vector_ElementOfImplCorpusType::new();
                let _patcher_thunks = rt::guard(&raw mut patcher_thunks);
                {
                    let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    let jump_table_address = TestingAssemblerBuffer::start(this_3) as usize;
                    rt::local!(jump_table_pair, WritableJumpTablePair);
                    let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    WritableJumpTablePair::ForTesting(
                        jump_table_pair,
                        jump_table_address,
                        TestingAssemblerBuffer::size(this_4) as usize,
                        jump_table_address,
                        {
                            let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                            TestingAssemblerBuffer::size(this_5)
                        } as usize,
                    );
                    let _jump_table_pair = rt::guard(jump_table_pair);
                    // Patch the jump table slot to jump to itself. This will later be patched
                    // by the patchers.
                    let slot_addr =
                        slot_start.wrapping_add(JumpTableAssembler::JumpSlotIndexToOffset(slot as u32) as usize);
                    JumpTableAssembler::PatchJumpTableSlot(jump_table_pair, slot_addr, kNullAddress, slot_addr);
                }
                // For each patcher, generate two thunks where this patcher can emit code
                // which finally jumps back to {slot} in the jump table.
                for _ in 0..2i32 * 3 {
                    let thunk = AllocateJumpTableThunk(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        slot_start.wrapping_add(slot_offset as usize),
                        thunk_slot_buffer,
                        used_thunk_slots,
                        &raw mut thunk_buffers,
                    );
                    {
                        rt::local!(write_scope, RwxMemoryWriteScopeForTesting);
                        RwxMemoryWriteScopeForTesting::ctor(write_scope);
                        let _write_scope = rt::guard(write_scope);
                        ZapCode(thunk, kThunkBufferSize);
                    }
                    vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut patcher_thunks, thunk);
                }
                // Start multiple runner threads that execute the jump table slot
                // concurrently.
                rt::local!(runners, list_JumpTableRunner);
                list_JumpTableRunner::ctor(runners);
                let _runners = rt::guard(runners);
                let mut runner: i32 = 0;
                while runner < kNumberOfRunnerThreads {
                    list_JumpTableRunner::emplace_back_Isolate_ptr_usize_i32_ref(
                        runners,
                        &mut TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        &mut slot_start.wrapping_add(slot_offset as usize),
                        &raw mut runner,
                    );
                    runner = runner.wrapping_add(1);
                }
                // Start multiple patcher thread that concurrently generate code and insert
                // jumps to that into the jump table slot.
                rt::local!(patchers, list_JumpTablePatcher);
                list_JumpTablePatcher::ctor(patchers);
                let _patchers = rt::guard(patchers);
                // Only one patcher should modify the jump table at a time.
                rt::local!(jump_table_mutex, Mutex);
                Mutex::ctor(jump_table_mutex);
                let _jump_table_mutex = rt::guard(jump_table_mutex);
                for i in 0..kNumberOfPatcherThreads {
                    list_JumpTablePatcher::emplace_back_Isolate_ptr_7b2c(
                        patchers,
                        &mut TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        &raw mut slot_start,
                        &raw mut slot,
                        vector_ElementOfImplCorpusType::op_index(
                            &raw mut patcher_thunks,
                            2i32.wrapping_mul(i) as usize,
                        ),
                        vector_ElementOfImplCorpusType::op_index(
                            &raw mut patcher_thunks,
                            2i32.wrapping_mul(i).wrapping_add(1) as usize,
                        ),
                        &mut { jump_table_mutex },
                    );
                }
                rt::store_volatile(global_stop_bit.p(), 0i32); // Signal runners to keep going.
                let mut begin_1 = list_JumpTableRunner::begin(runners);
                let end_1 = list_JumpTableRunner::end(runners);
                while __Cr_op_ne_T_T_62e59::<JumpTableRunner>(begin_1, end_1) {
                    let mut runner = begin_1.op_deref();
                    rt::check!(Thread::Start(runner as *mut Thread), V8_Fatal, c"runner.Start()");
                    __list_iterator::<JumpTableRunner>::op_inc(&raw mut begin_1);
                }
                let mut begin_2 = list_JumpTablePatcher::begin(patchers);
                let end_2 = list_JumpTablePatcher::end(patchers);
                while __Cr_op_ne_T_T_62e59::<JumpTablePatcher>(begin_2, end_2) {
                    let patcher = begin_2.op_deref();
                    rt::check!(Thread::Start(patcher as *mut Thread), V8_Fatal, c"patcher.Start()");
                    __list_iterator::<JumpTablePatcher>::op_inc(&raw mut begin_2);
                }
                let mut begin_3 = list_JumpTablePatcher::begin(patchers);
                let end_3 = list_JumpTablePatcher::end(patchers);
                while __Cr_op_ne_T_T_62e59::<JumpTablePatcher>(begin_3, end_3) {
                    let patcher = begin_3.op_deref();
                    Thread::Join(patcher as *mut Thread);
                    __list_iterator::<JumpTablePatcher>::op_inc(&raw mut begin_3);
                }
                rt::store_volatile(global_stop_bit.p(), -1i32); // Signal runners to stop.
                let mut begin_4 = list_JumpTableRunner::begin(runners);
                let end_4 = list_JumpTableRunner::end(runners);
                while __Cr_op_ne_T_T_62e59::<JumpTableRunner>(begin_4, end_4) {
                    let mut runner = begin_4.op_deref();
                    Thread::Join(runner as *mut Thread);
                    __list_iterator::<JumpTableRunner>::op_inc(&raw mut begin_4);
                }
            }
            slot = slot.wrapping_add(1);
        }
    }
}

pub static JumpTableAssemblerTest_JumpTablePatchingStress_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpTableAssemblerTest_JumpTablePatchingStress_Test_test_info_() {
    *JumpTableAssemblerTest_JumpTablePatchingStress_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_491f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpTableAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JumpTablePatchingStress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_29ef(),
            SuiteApiResolver_5e54::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver_5e54::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_491f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpTableAssemblerTest_JumpTablePatchingStress_Test>>(
                    TestFactoryImpl::<JumpTableAssemblerTest_JumpTablePatchingStress_Test>::internal_new_b0fbd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpTableAssemblerTest_JumpTablePatchingStress_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithInternalIsolateMixin<TestWithIsolate>>::wasm_dtor_0e9ae(
            this as *mut WithWasmTrapHandlerMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
