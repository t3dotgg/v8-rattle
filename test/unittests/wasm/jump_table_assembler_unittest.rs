// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/jump-table-assembler-unittest.cc

use crate::include::v8_internal::{KB, MB, NULL_ADDRESS};
use crate::include::v8_platform::PageAllocatorPermission;
use crate::lib::bitset::Bitset16383;
use crate::lib::list::{ListJumpTablePatcher, ListJumpTableRunner, __list_iterator, ne};
use crate::lib::memory::{
    UniquePtrJumpTableAssemblerTestJumpTablePatchingStressTest, UniquePtrTestingAssemblerBuffer, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::variant::variant_2;
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorTestingAssemblerBuffer};
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strong_alias::StrongAlias;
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
use crate::src::execution::simulator::GeneratedCode_3;
use crate::src::flags::flags::FlagValues;
use crate::src::utils::allocation::{JitPermission, get_platform_page_allocator, set_permissions};
use crate::src::utils::utils::zap_code;
use crate::src::wasm::jump_table_assembler::JumpTableAssembler;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_wasm_trap_handler_mixin;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixinTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static GLOBAL_STOP_BIT: rt::Global<i32> = rt::Global::new(0);

pub const JUMP_TABLE_SLOT_COUNT: i32 = 128;

pub const JUMP_TABLE_SIZE: u32 = 1024;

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

pub const BUFFER_SLOT_START_OFFSET: u32 = 65536;

pub unsafe fn allocate_jump_table_thunk(
    isolate: *mut Isolate,
    jump_target: usize,
    thunk_slot_buffer: *mut u8,
    used_slots: *mut Bitset16383,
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
        if !Bitset16383::test(used_slots, buffer_index as usize) {
            break;
        }
    }
    Bitset16383::set_with_pos(used_slots, buffer_index as usize, true);
    thunk_slot_buffer.add((buffer_index as usize).wrapping_mul(THUNK_BUFFER_SIZE)) as usize
}

pub unsafe fn compile_jump_table_thunk(isolate: *mut Isolate, thunk: usize, jump_target: usize) {
    rt::object!(write_scope = RwxMemoryWriteScopeForTesting::construct());
    rt::object!(
        masm = MacroAssembler::construct_zone_zone(
            <variant_2<*mut Zone, *mut AccountingAllocator>>::new(Isolate::allocator(isolate)),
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
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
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
    Assembler::j(masm as *mut Assembler, Condition::not_zero, &raw mut exit, LabelDistance::Far);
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, slot_address: usize, runner_id: i32) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"JumpTableRunner".as_ptr(), 0));
        (*this).base.vptr = &raw const JUMP_TABLE_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).slot_address = slot_address;
        (*this).runner_id = runner_id;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        GeneratedCode_3::<(), unsafe fn()>::call(&mut GeneratedCode_3::<(), unsafe fn()>::from_address(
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
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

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
        (*this).base.vptr = &raw const JUMP_TABLE_PATCHER_VTABLE.0.0.slots as *const rt::Table;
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
            let _jump_table_guard = rt::scoped(LockGuard::<Mutex>::new((*this).jump_table_mutex));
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
    pub base: WithWasmTrapHandlerMixinTestWithIsolate,
}

impl JumpTableAssemblerTestJumpTablePatchingStressTest {
    pub unsafe fn test_body(this: *mut Self) {
        let number_of_runner_threads: i32 = 5;
        let number_of_patcher_threads: i32 = 3;
        const { assert!(ASSEMBLER_BUFFER_SIZE >= JUMP_TABLE_SIZE as usize) };
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                ASSEMBLER_BUFFER_SIZE,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let object = buffer.arrow() as *const TestingAssemblerBuffer;
        let thunk_slot_buffer: *mut u8 =
            TestingAssemblerBuffer::start(object).offset(BUFFER_SLOT_START_OFFSET as isize);
        rt::local!(used_thunk_slots = Bitset16383::construct());
        TestingAssemblerBuffer::make_writable_and_executable(buffer.arrow());
        // Iterate through jump-table slots to hammer at different alignments within
        // the jump-table, thereby increasing stress for variable-length ISAs.
        let object_2 = buffer.arrow() as *const TestingAssemblerBuffer;
        let mut slot_start = TestingAssemblerBuffer::start(object_2) as usize;
        let mut slot: i32 = 0;
        while slot < JUMP_TABLE_SLOT_COUNT {
            {
                let slot_offset = JumpTableAssembler::jump_slot_index_to_offset(slot as u32);
                rt::scoped!(VectorTestingAssemblerBuffer, thunk_buffers = VectorTestingAssemblerBuffer::new());
                rt::scoped!(
                    VectorElementOfImplCorpusTypeAllocator,
                    patcher_thunks = VectorElementOfImplCorpusTypeAllocator::new()
                );
                {
                    let object_3 = buffer.arrow() as *const TestingAssemblerBuffer;
                    let jump_table_address = TestingAssemblerBuffer::start(object_3) as usize;
                    rt::local!(jump_table_pair, WritableJumpTablePair);
                    let object_4 = buffer.arrow() as *const TestingAssemblerBuffer;
                    WritableJumpTablePair::for_testing(
                        jump_table_pair,
                        jump_table_address,
                        TestingAssemblerBuffer::size(object_4) as usize,
                        jump_table_address,
                        {
                            let object_5 = buffer.arrow() as *const TestingAssemblerBuffer;
                            TestingAssemblerBuffer::size(object_5)
                        } as usize,
                    );
                    let _jump_table_pair = rt::guard(jump_table_pair);
                    // Patch the jump table slot to jump to itself. This will later be patched
                    // by the patchers.
                    let slot_addr =
                        slot_start.wrapping_add(JumpTableAssembler::jump_slot_index_to_offset(slot as u32) as usize);
                    JumpTableAssembler::patch_jump_table_slot(jump_table_pair, slot_addr, NULL_ADDRESS, slot_addr);
                }
                // For each patcher, generate two thunks where this patcher can emit code
                // which finally jumps back to {slot} in the jump table.
                for _ in 0..2i32 * 3 {
                    let thunk =
                        allocate_jump_table_thunk(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            slot_start.wrapping_add(slot_offset as usize),
                            thunk_slot_buffer,
                            used_thunk_slots,
                            &raw mut thunk_buffers,
                        );
                    {
                        rt::object!(write_scope = RwxMemoryWriteScopeForTesting::construct());
                        zap_code(thunk, THUNK_BUFFER_SIZE);
                    }
                    VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut patcher_thunks, thunk);
                }
                // Start multiple runner threads that execute the jump table slot
                // concurrently.
                rt::object!(runners = ListJumpTableRunner::construct());
                let mut runner: i32 = 0;
                while runner < number_of_runner_threads {
                    ListJumpTableRunner::emplace_back::<*mut *mut Isolate, usize, i32, *mut Isolate, *mut i32>(
                        runners,
                        &mut WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        ),
                        &mut slot_start.wrapping_add(slot_offset as usize),
                        &raw mut runner,
                    );
                    runner = runner.wrapping_add(1);
                }
                // Start multiple patcher thread that concurrently generate code and insert
                // jumps to that into the jump table slot.
                rt::object!(patchers = ListJumpTablePatcher::construct());
                // Only one patcher should modify the jump table at a time.
                rt::object!(jump_table_mutex = Mutex::construct());
                for i in 0..number_of_patcher_threads {
                    ListJumpTablePatcher::emplace_back_isolate(
                        patchers,
                        &mut WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        ),
                        &raw mut slot_start,
                        &raw mut slot,
                        VectorElementOfImplCorpusTypeAllocator::index(&raw mut patcher_thunks, (2 * i) as usize),
                        VectorElementOfImplCorpusTypeAllocator::index(&raw mut patcher_thunks, (2 * i + 1) as usize),
                        &mut { jump_table_mutex },
                    );
                }
                rt::store_volatile(GLOBAL_STOP_BIT.p(), 0i32); // Signal runners to keep going.
                let mut begin = ListJumpTableRunner::begin(runners);
                let end = ListJumpTableRunner::end(runners);
                while ne::<JumpTableRunner>(begin, end) {
                    let mut runner = begin.deref();
                    check!(Thread::start(runner as *mut Thread), c"runner.Start()");
                    __list_iterator::<JumpTableRunner>::inc(&raw mut begin);
                }
                let mut begin_2 = ListJumpTablePatcher::begin(patchers);
                let end_2 = ListJumpTablePatcher::end(patchers);
                while ne::<JumpTablePatcher>(begin_2, end_2) {
                    let patcher = begin_2.deref();
                    check!(Thread::start(patcher as *mut Thread), c"patcher.Start()");
                    __list_iterator::<JumpTablePatcher>::inc(&raw mut begin_2);
                }
                let mut begin_3 = ListJumpTablePatcher::begin(patchers);
                let end_3 = ListJumpTablePatcher::end(patchers);
                while ne::<JumpTablePatcher>(begin_3, end_3) {
                    let patcher = begin_3.deref();
                    Thread::join(patcher as *mut Thread);
                    __list_iterator::<JumpTablePatcher>::inc(&raw mut begin_3);
                }
                rt::store_volatile(GLOBAL_STOP_BIT.p(), -1i32); // Signal runners to stop.
                let mut begin_4 = ListJumpTableRunner::begin(runners);
                let end_4 = ListJumpTableRunner::end(runners);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrJumpTableAssemblerTestJumpTablePatchingStressTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"JumpTableAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"JumpTablePatchingStress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_wasm_trap_handler_mixin(),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<WithWasmTrapHandlerMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/jump-table-assembler-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrJumpTableAssemblerTestJumpTablePatchingStressTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<JumpTableAssemblerTestJumpTablePatchingStressTest>>(TestFactoryImplVtable::<JumpTableAssemblerTestJumpTablePatchingStressTest>::new_jump_table_assembler_test_jump_table_patching_stress_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpTableAssemblerTestJumpTablePatchingStressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixinTestWithIsolate::construct(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const JUMP_TABLE_ASSEMBLER_TEST_JUMP_TABLE_PATCHING_STRESS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        WithWasmTrapHandlerMixinTestWithIsolate::destroy(this as *mut WithWasmTrapHandlerMixinTestWithIsolate);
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
