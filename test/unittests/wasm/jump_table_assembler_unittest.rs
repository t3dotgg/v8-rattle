// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/jump-table-assembler-unittest.cc

use std::ptr;
use crate::include::v8_internal::{KB, MB, NULL_ADDRESS};
use crate::include::v8_platform::PageAllocatorPermission;
use crate::lib::bitset::{__bitset, bitset};
use crate::lib::list::{list, ne};
use crate::lib::memory::{
    UniquePtrJumpTableAssemblerTestJumpTablePatchingStressTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::variant::variant_3;
use crate::lib::vector::{VectorTestingAssemblerBuffer, vector};
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode, external_assembler_buffer};
use crate::src::codegen::flush_instruction_cache::flush_instruction_cache;
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{Condition, Immediate, Operand};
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
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_wasm_trap_handler_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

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
    isolate: Ptr<Isolate>,
    jump_target: usize,
    thunk_slot_buffer: Ptr<u8>,
    used_slots: Ptr<bitset<16383, __bitset<256, 16383>>>,
    thunk_buffers: Ptr<VectorTestingAssemblerBuffer>,
) -> usize {
    // To guarantee that the branch range lies within the near-call range,
    // generate the thunk in the same (kMaxWasmCodeSpaceSize-sized) buffer as the
    // jump_target itself.
    //
    // Allocate a slot that we haven't already used. This is necessary because
    // each test iteration expects to generate two unique addresses and we leave
    // each slot executable (and not writable).
    let rng = isolate.random_number_generator();
    // Ensure a chance of completion without too much thrashing.
    // DCHECK(used_slots->count() < (used_slots->size() / 2));
    let mut buffer_index: i32 = 0;
    loop {
        buffer_index = rng.next_int_with_max(AVAILABLE_BUFFER_SLOTS as i32);
        if !used_slots.test(buffer_index as usize) {
            break;
        }
    }
    used_slots.set_with_pos(buffer_index as usize, true);
    thunk_slot_buffer.add((buffer_index as usize).wrapping_mul(THUNK_BUFFER_SIZE)).raw() as usize
}

pub unsafe fn compile_jump_table_thunk(isolate: Ptr<Isolate>, thunk: usize, jump_target: usize) {
    rt::object!(write_scope = RwxMemoryWriteScopeForTesting::construct());
    rt::object!(
        masm = MacroAssembler::construct_zone_zone(
            variant_3::new::<_, Ptr<AccountingAllocator>>(isolate.allocator()),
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
                emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                is_wasm: false
            },
            CodeObjectRequired::new(false),
            external_assembler_buffer(Ptr::new(thunk as *mut rt::c_void), THUNK_BUFFER_SIZE as i32)
        )
    );
    let mut exit = Label::new();
    let scratch = RETURN_REGISTER0;
    let stop_bit_address = GLOBAL_STOP_BIT.p().raw() as usize;
    masm.move_usize(scratch, stop_bit_address, RelocInfoMode::NO_INFO);
    masm.testl::<Operand, Immediate>(
        {
            rt::local!(v = Operand::construct(scratch, 0));
            *v
        },
        Immediate::new(1),
    );
    masm.j(Condition::NOT_ZERO, exit.p(), LabelDistance::Far);
    masm.jump_usize(jump_target, RelocInfoMode::NO_INFO);
    masm.bind(exit.p());
    masm.ret();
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
    pub isolate: Ptr<Isolate>,
    pub slot_address: usize,
    pub runner_id: i32,
}

rt::derives!(JumpTableRunner, base: Thread);

impl JumpTableRunner {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<JumpTableRunnerVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, slot_address: usize, runner_id: i32) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"JumpTableRunner".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(JUMP_TABLE_RUNNER_VTABLE));
        self.m().isolate = isolate;
        self.m().slot_address = slot_address;
        self.m().runner_id = runner_id;
    }

    #[inline]
    pub unsafe fn run(&self) {
        GeneratedCode::<unsafe fn()>::call_void(
            Ptr::to(&mut GeneratedCode::<unsafe fn()>::from_address_void(self.isolate.raw(), self.slot_address)).raw(),
        );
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
    type_info: ptr::null(),
    slots: JumpTableRunnerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpTablePatcher {
    pub base: Thread,
    pub isolate: Ptr<Isolate>,
    pub slot_start: usize,
    pub slot_index: u32,
    pub thunks: [usize; 2],
    pub jump_table_mutex: Ptr<Mutex>,
}

rt::derives!(JumpTablePatcher, base: Thread);

impl JumpTablePatcher {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<JumpTablePatcherVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        slot_start: usize,
        slot_index: u32,
        thunk1: usize,
        thunk2: usize,
        jump_table_mutex: Ptr<Mutex>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"JumpTablePatcher".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(JUMP_TABLE_PATCHER_VTABLE));
        self.m().isolate = isolate;
        self.m().slot_start = slot_start;
        self.m().slot_index = slot_index;
        self.m().thunks = [thunk1, thunk2];
        self.m().jump_table_mutex = jump_table_mutex;
    }

    #[inline]
    pub unsafe fn run(&self) {
        let slot_address =
            self.slot_start.wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(self.slot_index) as usize);
        // First, emit code to the two thunks.
        for thunk in rt::values_in(self.thunks.p()) {
            compile_jump_table_thunk(self.isolate, thunk, slot_address);
        }
        // Then, repeatedly patch the jump table to jump to one of the two thunks.
        rt::object!(
            jump_table_pair = WritableJumpTablePair::for_testing(
                self.slot_start,
                JumpTableAssembler::jump_slot_index_to_offset(self.slot_index.wrapping_add(1)) as usize,
                self.slot_start,
                JumpTableAssembler::jump_slot_index_to_offset(self.slot_index.wrapping_add(1)) as usize
            )
        );
        let number_of_patch_iterations: i32 = 64;
        for i in 0..number_of_patch_iterations {
            let _jump_table_guard = rt::scoped(MutexGuard::new(self.jump_table_mutex));
            let slot_addr =
                self.slot_start.wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(self.slot_index) as usize);
            JumpTableAssembler::patch_jump_table_slot(
                jump_table_pair,
                slot_addr,
                NULL_ADDRESS,
                *self.thunks.p().cast::<usize>().offset((i % 2) as isize),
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
    type_info: ptr::null(),
    slots: JumpTablePatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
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

rt::derives!(JumpTableAssemblerTestJumpTablePatchingStressTest, base: WithWasmTrapHandlerMixin<InternalTestWithIsolate>);

impl JumpTableAssemblerTestJumpTablePatchingStressTest {
    pub unsafe fn test_body(&self) {
        let number_of_runner_threads: i32 = 5;
        let number_of_patcher_threads: i32 = 3;
        const { assert!(ASSEMBLER_BUFFER_SIZE >= JUMP_TABLE_SIZE as usize) };
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(ASSEMBLER_BUFFER_SIZE, Ptr::null(), JitPermission::MapAsJittable));
        let thunk_slot_buffer = buffer.start().offset(BUFFER_SLOT_START_OFFSET as isize);
        rt::local!(used_thunk_slots = bitset::<16383, __bitset<256, 16383>>::construct());
        buffer.make_writable_and_executable();
        // Iterate through jump-table slots to hammer at different alignments within
        // the jump-table, thereby increasing stress for variable-length ISAs.
        let mut slot_start = buffer.start().raw() as usize;
        let mut slot: i32 = 0;
        while slot < JUMP_TABLE_SLOT_COUNT {
            {
                let slot_offset = JumpTableAssembler::jump_slot_index_to_offset(slot as u32);
                rt::scoped!(VectorTestingAssemblerBuffer, thunk_buffers = VectorTestingAssemblerBuffer::new());
                rt::scoped!(vector<usize, allocator<usize>>, patcher_thunks = vector::<usize, allocator<usize>>::new());
                {
                    let jump_table_address = buffer.start().raw() as usize;
                    rt::object!(
                        jump_table_pair = WritableJumpTablePair::for_testing(
                            jump_table_address,
                            buffer.size() as usize,
                            jump_table_address,
                            buffer.size() as usize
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
                        TestWithIsolate::i_isolate(self),
                        slot_start.wrapping_add(slot_offset as usize),
                        thunk_slot_buffer,
                        used_thunk_slots,
                        thunk_buffers.p(),
                    );
                    {
                        rt::object!(write_scope = RwxMemoryWriteScopeForTesting::construct());
                        zap_code(thunk, THUNK_BUFFER_SIZE);
                    }
                    patcher_thunks.push_back_copy_usize_2(thunk);
                }
                // Start multiple runner threads that execute the jump table slot
                // concurrently.
                rt::object!(runners = list::<JumpTableRunner, allocator<JumpTableRunner>>::construct());
                let mut runner: i32 = 0;
                while runner < number_of_runner_threads {
                    runners.emplace_back_2::<_, Ptr<i32>, _, _, Isolate>(
                        Ptr::to(&mut TestWithIsolate::i_isolate(self)),
                        Ptr::to(&mut slot_start.wrapping_add(slot_offset as usize)),
                        runner.p(),
                    );
                    runner = runner.wrapping_add(1);
                }
                // Start multiple patcher thread that concurrently generate code and insert
                // jumps to that into the jump table slot.
                rt::object!(patchers = list::<JumpTablePatcher, allocator<JumpTablePatcher>>::construct());
                // Only one patcher should modify the jump table at a time.
                rt::object!(jump_table_mutex = Mutex::construct());
                for i in 0..number_of_patcher_threads {
                    patchers.emplace_back_usize_ref(
                        Ptr::to(&mut TestWithIsolate::i_isolate(self)),
                        slot_start.p(),
                        slot.p(),
                        patcher_thunks.index_mut((2 * i) as usize),
                        patcher_thunks.index_mut((2 * i + 1) as usize),
                        Ptr::to(&mut { jump_table_mutex }),
                    );
                }
                rt::store_volatile(GLOBAL_STOP_BIT.p(), 0i32); // Signal runners to keep going.
                let begin = runners.begin_mut();
                let end = runners.end_mut();
                while ne(begin, end) {
                    let mut runner = begin.deref();
                    check!(runner.start(), c"runner.Start()");
                    begin.inc();
                }
                let begin_2 = patchers.begin_mut();
                let end_2 = patchers.end_mut();
                while ne(begin_2, end_2) {
                    let patcher = begin_2.deref();
                    check!(patcher.start(), c"patcher.Start()");
                    begin_2.inc();
                }
                let begin_3 = patchers.begin_mut();
                let end_3 = patchers.end_mut();
                while ne(begin_3, end_3) {
                    let patcher = begin_3.deref();
                    patcher.join();
                    begin_3.inc();
                }
                rt::store_volatile(GLOBAL_STOP_BIT.p(), -1i32); // Signal runners to stop.
                let begin_4 = runners.begin_mut();
                let end_4 = runners.end_mut();
                while ne(begin_4, end_4) {
                    let mut runner = begin_4.deref();
                    runner.join();
                    begin_4.inc();
                }
            }
            slot = slot.wrapping_add(1);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpTableAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"JumpTablePatchingStress".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 267)).0), get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_set_up_case_or_suite(c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".p(), 267), SuiteApiResolver::<WithWasmTrapHandlerMixin<InternalTestWithIsolate>>::get_tear_down_case_or_suite(c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".p(), 267), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpTableAssemblerTestJumpTablePatchingStressTest>(TestFactoryImpl::<JumpTableAssemblerTestJumpTablePatchingStressTest>::new_jump_table_assembler_test_jump_table_patching_stress_test())).0).release().cast())
    };
}

impl JumpTableAssemblerTestJumpTablePatchingStressTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JUMP_TABLE_ASSEMBLER_TEST_JUMP_TABLE_PATCHING_STRESS_TEST_VTABLE));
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
    pub unsafe fn destroy(&self) { WithWasmTrapHandlerMixin::<InternalTestWithIsolate>::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpTableAssemblerTestJumpTablePatchingStressTestVtable {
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
