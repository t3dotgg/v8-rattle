// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/jump-table-assembler-unittest.cc

use crate::include::v8_internal::{KB, MB, NULL_ADDRESS};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::PageAllocatorPermission;
use crate::lib::bitset::{__bitset, bitset};
use crate::lib::list::{__list_iterator, list, ne};
use crate::lib::memory::{
    UniquePtrJumpTableAssemblerTestJumpTablePatchingStressTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::variant::{UnionZone, __traits_2, variant_2};
use crate::lib::vector::{VectorTestingAssemblerBuffer, vector};
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode, external_assembler_buffer};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate, Operand};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::RETURN_REGISTER0;
use crate::src::common::code_memory_access::{RwxMemoryWriteScopeForTesting, WritableJumpTablePair};
use crate::src::common::globals::DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCode;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::allocation::{JitPermission, get_platform_page_allocator, set_permissions};
use crate::src::utils::utils::zap_code;
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_wasm_trap_handler_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static GLOBAL_STOP_BIT: rt::Global<i32> = rt::Global::new(0);

pub const JUMP_TABLE_SLOT_COUNT: i32 = 128;

pub const JUMP_TABLE_SIZE: u32 = (JUMP_TABLE_SLOT_COUNT as u32 + JumpTableAssembler::JUMP_TABLE_SLOTS_PER_LINE as u32
    - 1)
    / JumpTableAssembler::JUMP_TABLE_SLOTS_PER_LINE as u32
    * JumpTableAssembler::JUMP_TABLE_LINE_SIZE as u32;

/// This must be a safe commit page size so we pick the largest OS page size that
/// V8 is known to support. Arm64 linux can support up to 64k at runtime.
pub const THUNK_BUFFER_SIZE: usize = (64 * KB) as usize;

/// We need the branches (from compile_jump_table_thunk) to be within near-call
/// range of the jump table slots. The address hint to allocate_assembler_buffer
/// is not reliable enough to guarantee that we can always achieve this with
/// separate allocations, so we generate all code in a single
/// kMaxCodeMemory-sized chunk.
pub const ASSEMBLER_BUFFER_SIZE: usize = DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB as usize * MB as usize;

pub const AVAILABLE_BUFFER_SLOTS: u32 = ((ASSEMBLER_BUFFER_SIZE - JUMP_TABLE_SIZE as usize) / THUNK_BUFFER_SIZE) as u32;

pub const BUFFER_SLOT_START_OFFSET: u32 = (JUMP_TABLE_SIZE + 65535) & 0xffff0000;

pub unsafe fn allocate_jump_table_thunk(
    isolate: *mut Isolate,
    jump_target: usize,
    thunk_slot_buffer: *mut u8,
    used_slots: *mut bitset<16383, __bitset<256, 16383>>,
    thunk_buffers: *mut VectorTestingAssemblerBuffer,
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
        buffer_index = RandomNumberGenerator::next_int_with_max(rng, AVAILABLE_BUFFER_SLOTS as i32);
        if !bitset::<16383, __bitset<256, 16383>>::test(used_slots, buffer_index as usize) {
            break;
        }
    }
    bitset::<16383, __bitset<256, 16383>>::set_with_pos(used_slots, buffer_index as usize, true);
    thunk_slot_buffer.add((buffer_index as usize).wrapping_mul(THUNK_BUFFER_SIZE)) as usize
}

pub unsafe fn compile_jump_table_thunk(isolate: *mut Isolate, thunk: usize, jump_target: usize) {
    rt::object!(write_scope = RwxMemoryWriteScopeForTesting::construct());
    rt::object!(
        masm = MacroAssembler::construct_zone_zone(
            variant_2::<__traits_2<*mut Zone, *mut AccountingAllocator>, UnionZone>::new::<
                *mut AccountingAllocator,
                *mut AccountingAllocator,
            >(Isolate::allocator(isolate)),
            AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                is_wasm: false
            },
            CodeObjectRequired::new(false),
            external_assembler_buffer(thunk as *mut rt::c_void, THUNK_BUFFER_SIZE as i32)
        )
    );
    let mut exit = Label::new();
    let scratch = RETURN_REGISTER0;
    let stop_bit_address = GLOBAL_STOP_BIT.p() as usize;
    MacroAssembler::move_usize(masm, scratch, stop_bit_address, RelocInfoMode::NO_INFO);
    Assembler::testl::<Operand, Immediate>(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(scratch, 0));
            *v
        },
        Immediate::new(1),
    );
    Assembler::j(masm as *mut Assembler, Condition::NOT_ZERO, &raw mut exit, LabelDistance::Far);
    MacroAssembler::jump_usize(masm, jump_target, RelocInfoMode::NO_INFO);
    Assembler::bind(masm as *mut Assembler, &raw mut exit);
    MacroAssembler::ret(masm);
    flush_instruction_cache(thunk, THUNK_BUFFER_SIZE);
    // MacOS on arm64 refuses {mprotect} calls to toggle permissions of RWX
    // memory. Simply do nothing here, as the space will by default be executable
    // and non-writable for the JumpTableRunner.

    check!(
        set_permissions(get_platform_page_allocator(), thunk, THUNK_BUFFER_SIZE, PageAllocatorPermission::ReadExecute),
        c"SetPermissions(GetPlatformPageAllocator(), thunk, kThunkBufferSize, v8::PageAllocator::kReadExecute)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableRunner {
    pub base: Thread,
    pub isolate: *mut Isolate,
    pub slot_address: usize,
    pub runner_id: i32,
}

impl JumpTableRunner {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const JumpTableRunnerVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

rt::forward!(JumpTableRunner as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl JumpTableRunner {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, slot_address: usize, runner_id: i32) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"JumpTableRunner".as_ptr(), 0));
        (*this).base.vptr = rt::table!(JUMP_TABLE_RUNNER_VTABLE);
        (*this).isolate = isolate;
        (*this).slot_address = slot_address;
        (*this).runner_id = runner_id;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        GeneratedCode::<unsafe fn()>::call_void(&mut GeneratedCode::<unsafe fn()>::from_address_void(
            (*this).isolate,
            (*this).slot_address,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableRunnerVtable {
    pub destroy: unsafe fn(*mut JumpTableRunner),
    pub delete: unsafe fn(*mut JumpTableRunner),
    pub run: unsafe fn(*mut JumpTableRunner),
    pub notify_started_and_dispatch: unsafe fn(*mut JumpTableRunner),
    pub dispatch: unsafe fn(*mut JumpTableRunner),
}

pub static JUMP_TABLE_RUNNER_VTABLE: rt::Const<(rt::VTable<JumpTableRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpTableRunnerVtable {
        destroy: JumpTableRunner::destroy,
        delete: |p0| unsafe {
            JumpTableRunner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: JumpTableRunner::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTablePatcher {
    pub base: Thread,
    pub isolate: *mut Isolate,
    pub slot_start: usize,
    pub slot_index: u32,
    pub thunks: [usize; 2],
    pub jump_table_mutex: *mut Mutex,
}

impl JumpTablePatcher {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const JumpTablePatcherVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

rt::forward!(JumpTablePatcher as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl JumpTablePatcher {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        slot_start: usize,
        slot_index: u32,
        thunk1: usize,
        thunk2: usize,
        jump_table_mutex: *mut Mutex,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"JumpTablePatcher".as_ptr(), 0));
        (*this).base.vptr = rt::table!(JUMP_TABLE_PATCHER_VTABLE);
        (*this).isolate = isolate;
        (*this).slot_start = slot_start;
        (*this).slot_index = slot_index;
        (*this).thunks = [thunk1, thunk2];
        (*this).jump_table_mutex = jump_table_mutex;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let slot_address =
            (*this).slot_start.wrapping_add(JumpTableAssembler::jump_slot_index_to_offset((*this).slot_index) as usize);
        // First, emit code to the two thunks.
        for thunk in rt::values_in(&raw const (*this).thunks) {
            compile_jump_table_thunk((*this).isolate, thunk, slot_address);
        }
        // Then, repeatedly patch the jump table to jump to one of the two thunks.
        rt::object!(
            jump_table_pair = WritableJumpTablePair::for_testing(
                (*this).slot_start,
                JumpTableAssembler::jump_slot_index_to_offset((*this).slot_index.wrapping_add(1)) as usize,
                (*this).slot_start,
                JumpTableAssembler::jump_slot_index_to_offset((*this).slot_index.wrapping_add(1)) as usize
            )
        );
        let number_of_patch_iterations: i32 = 64;
        for i in 0..number_of_patch_iterations {
            let _jump_table_guard = rt::scoped(MutexGuard::new((*this).jump_table_mutex));
            let slot_addr = (*this)
                .slot_start
                .wrapping_add(JumpTableAssembler::jump_slot_index_to_offset((*this).slot_index) as usize);
            JumpTableAssembler::patch_jump_table_slot(
                jump_table_pair,
                slot_addr,
                NULL_ADDRESS,
                *(&raw mut (*this).thunks as *mut usize).offset((i % 2) as isize),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTablePatcherVtable {
    pub destroy: unsafe fn(*mut JumpTablePatcher),
    pub delete: unsafe fn(*mut JumpTablePatcher),
    pub run: unsafe fn(*mut JumpTablePatcher),
    pub notify_started_and_dispatch: unsafe fn(*mut JumpTablePatcher),
    pub dispatch: unsafe fn(*mut JumpTablePatcher),
}

pub static JUMP_TABLE_PATCHER_VTABLE: rt::Const<(rt::VTable<JumpTablePatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpTablePatcherVtable {
        destroy: JumpTablePatcher::destroy,
        delete: |p0| unsafe {
            JumpTablePatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: JumpTablePatcher::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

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
pub struct JumpTableAssemblerTestJumpTablePatchingStressTest {
    pub base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>,
}

impl JumpTableAssemblerTestJumpTablePatchingStressTest {
    pub unsafe fn test_body(this: *mut Self) {
        let number_of_runner_threads: i32 = 5;
        let number_of_patcher_threads: i32 = 3;
        const { assert!(ASSEMBLER_BUFFER_SIZE >= JUMP_TABLE_SIZE as usize) };
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(ASSEMBLER_BUFFER_SIZE, std::ptr::null_mut::<rt::c_void>(), JitPermission::MapAsJittable));
        let thunk_slot_buffer = TestingAssemblerBuffer::start(buffer.arrow()).offset(BUFFER_SLOT_START_OFFSET as isize);
        rt::local!(used_thunk_slots = bitset::<16383, __bitset<256, 16383>>::construct());
        TestingAssemblerBuffer::make_writable_and_executable(buffer.arrow());
        // Iterate through jump-table slots to hammer at different alignments within
        // the jump-table, thereby increasing stress for variable-length ISAs.
        let mut slot_start = TestingAssemblerBuffer::start(buffer.arrow()) as usize;
        let mut slot: i32 = 0;
        while slot < JUMP_TABLE_SLOT_COUNT {
            {
                let slot_offset = JumpTableAssembler::jump_slot_index_to_offset(slot as u32);
                rt::scoped!(VectorTestingAssemblerBuffer, thunk_buffers = VectorTestingAssemblerBuffer::new());
                rt::scoped!(vector<usize, allocator<usize>>, patcher_thunks = vector::<usize, allocator<usize>>::new());
                {
                    let jump_table_address = TestingAssemblerBuffer::start(buffer.arrow()) as usize;
                    rt::object!(
                        jump_table_pair = WritableJumpTablePair::for_testing(
                            jump_table_address,
                            TestingAssemblerBuffer::size(buffer.arrow()) as usize,
                            jump_table_address,
                            TestingAssemblerBuffer::size(buffer.arrow()) as usize
                        )
                    );
                    // Patch the jump table slot to jump to itself. This will later be patched
                    // by the patchers.
                    let slot_addr =
                        slot_start.wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot as u32) as usize);
                    JumpTableAssembler::patch_jump_table_slot(jump_table_pair, slot_addr, NULL_ADDRESS, slot_addr);
                }
                // For each patcher, generate two thunks where this patcher can emit code
                // which finally jumps back to {slot} in the jump table.
                for _ in 0..2i32 * 3 {
                    let thunk = allocate_jump_table_thunk(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        slot_start.wrapping_add(slot_offset as usize),
                        thunk_slot_buffer,
                        used_thunk_slots,
                        &raw mut thunk_buffers,
                    );
                    {
                        rt::object!(write_scope = RwxMemoryWriteScopeForTesting::construct());
                        zap_code(thunk, THUNK_BUFFER_SIZE);
                    }
                    vector::<usize, allocator<usize>>::push_back_copy_usize_2(&raw mut patcher_thunks, thunk);
                }
                // Start multiple runner threads that execute the jump table slot
                // concurrently.
                rt::object!(runners = list::<JumpTableRunner, allocator<JumpTableRunner>>::construct());
                let mut runner: i32 = 0;
                while runner < number_of_runner_threads {
                    list::<JumpTableRunner, allocator<JumpTableRunner>>::emplace_back::<
                        *mut *mut Isolate,
                        usize,
                        i32,
                        *mut Isolate,
                        *mut i32,
                    >(
                        runners,
                        &mut TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        &mut slot_start.wrapping_add(slot_offset as usize),
                        &raw mut runner,
                    );
                    runner = runner.wrapping_add(1);
                }
                // Start multiple patcher thread that concurrently generate code and insert
                // jumps to that into the jump table slot.
                rt::object!(patchers = list::<JumpTablePatcher, allocator<JumpTablePatcher>>::construct());
                // Only one patcher should modify the jump table at a time.
                rt::object!(jump_table_mutex = Mutex::construct());
                for i in 0..number_of_patcher_threads {
                    list::<JumpTablePatcher, allocator<JumpTablePatcher>>::emplace_back_isolate(
                        patchers,
                        &mut TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        &raw mut slot_start,
                        &raw mut slot,
                        vector::<usize, allocator<usize>>::index_mut(&raw mut patcher_thunks, (2 * i) as usize),
                        vector::<usize, allocator<usize>>::index_mut(&raw mut patcher_thunks, (2 * i + 1) as usize),
                        &mut { jump_table_mutex },
                    );
                }
                rt::store_volatile(GLOBAL_STOP_BIT.p(), 0i32); // Signal runners to keep going.
                let mut begin = list::<JumpTableRunner, allocator<JumpTableRunner>>::begin_mut(runners);
                let end = list::<JumpTableRunner, allocator<JumpTableRunner>>::end_mut(runners);
                while ne::<JumpTableRunner>(begin, end) {
                    let mut runner = begin.deref();
                    check!(Thread::start(runner as *mut Thread), c"runner.Start()");
                    __list_iterator::<JumpTableRunner>::inc(&raw mut begin);
                }
                let mut begin_2 = list::<JumpTablePatcher, allocator<JumpTablePatcher>>::begin_mut(patchers);
                let end_2 = list::<JumpTablePatcher, allocator<JumpTablePatcher>>::end_mut(patchers);
                while ne::<JumpTablePatcher>(begin_2, end_2) {
                    let patcher = begin_2.deref();
                    check!(Thread::start(patcher as *mut Thread), c"patcher.Start()");
                    __list_iterator::<JumpTablePatcher>::inc(&raw mut begin_2);
                }
                let mut begin_3 = list::<JumpTablePatcher, allocator<JumpTablePatcher>>::begin_mut(patchers);
                let end_3 = list::<JumpTablePatcher, allocator<JumpTablePatcher>>::end_mut(patchers);
                while ne::<JumpTablePatcher>(begin_3, end_3) {
                    let patcher = begin_3.deref();
                    Thread::join(patcher as *mut Thread);
                    __list_iterator::<JumpTablePatcher>::inc(&raw mut begin_3);
                }
                rt::store_volatile(GLOBAL_STOP_BIT.p(), -1i32); // Signal runners to stop.
                let mut begin_4 = list::<JumpTableRunner, allocator<JumpTableRunner>>::begin_mut(runners);
                let end_4 = list::<JumpTableRunner, allocator<JumpTableRunner>>::end_mut(runners);
                while ne::<JumpTableRunner>(begin_4, end_4) {
                    let mut runner = begin_4.deref();
                    Thread::join(runner as *mut Thread);
                    __list_iterator::<JumpTableRunner>::inc(&raw mut begin_4);
                }
            }
            slot = slot.wrapping_add(1);
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpTableAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JumpTablePatchingStress".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 267)).0, get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".as_ptr(), 267), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".as_ptr(), 267), UniquePtrJumpTableAssemblerTestJumpTablePatchingStressTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpTableAssemblerTestJumpTablePatchingStressTest>, UniquePtrJumpTableAssemblerTestJumpTablePatchingStressTest>(TestFactoryImpl::<JumpTableAssemblerTestJumpTablePatchingStressTest>::new_jump_table_assembler_test_jump_table_patching_stress_test())).0) as *mut TestFactoryBase)
    };
}

impl JumpTableAssemblerTestJumpTablePatchingStressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::construct(
            this as *mut WithWasmTrapHandlerMixin<InternalTestWithIsolate>,
        );
        *(this as *mut *const rt::Table) = rt::table!(JUMP_TABLE_ASSEMBLER_TEST_JUMP_TABLE_PATCHING_STRESS_TEST_VTABLE);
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

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::destroy(
            this as *mut WithWasmTrapHandlerMixin<InternalTestWithIsolate>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTableAssemblerTestJumpTablePatchingStressTestVtable {
    pub destroy: unsafe fn(*mut JumpTableAssemblerTestJumpTablePatchingStressTest),
    pub delete: unsafe fn(*mut JumpTableAssemblerTestJumpTablePatchingStressTest),
    pub set_up: unsafe fn(*mut JumpTableAssemblerTestJumpTablePatchingStressTest),
    pub tear_down: unsafe fn(*mut JumpTableAssemblerTestJumpTablePatchingStressTest),
    pub test_body: unsafe fn(*mut JumpTableAssemblerTestJumpTablePatchingStressTest),
    pub setup: unsafe fn(*mut JumpTableAssemblerTestJumpTablePatchingStressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_TABLE_ASSEMBLER_TEST_JUMP_TABLE_PATCHING_STRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpTableAssemblerTestJumpTablePatchingStressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpTableAssemblerTestJumpTablePatchingStressTestVtable {
        destroy: JumpTableAssemblerTestJumpTablePatchingStressTest::destroy,
        delete: |p0| unsafe {
            JumpTableAssemblerTestJumpTablePatchingStressTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpTableAssemblerTestJumpTablePatchingStressTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
