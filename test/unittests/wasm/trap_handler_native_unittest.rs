// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/trap-handler-native-unittest.cc

use std::marker::PhantomData;
use std::ptr;
use crate::imports::sigemptyset;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{CreateParams, Isolate};
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::sys::ucontext::{REG_RIP, ucontext_t};
use crate::src::api::api::try_handle_web_assembly_trap_posix;
use crate::src::base::logging::{check, check_5, check_not_null};
use crate::src::base::strong_alias::{CodeObjectRequired, SharedFlag};
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{Immediate, Operand};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{R10, Register};
use crate::src::execution::isolate;
use crate::src::execution::simulator::GeneratedCode;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::backing_store::{BackingStore, WasmMemoryFlag};
use crate::src::trap_handler::handler_outside::{register_handler_data, release_handler_data, set_landing_pad};
use crate::src::trap_handler::handler_outside_posix::remove_trap_handler;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::allocation::{JitPermission, get_random_mmap_addr};
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterfaceVtable,
    expect_eq, expect_eq_2, expect_false, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values_with_2_args;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, TestMetaFactory, TestParamInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub const SCRATCH: Register = R10;

pub static G_TEST_HANDLER_EXECUTED: rt::Global<bool> = rt::Global::new(false);

pub static G_OLD_SEGV_ACTION: rt::Global<sigaction> = rt::Global::zeroed();

/// FPE or TRAP, depending on x64 or arm64.
pub static G_OLD_OTHER_ACTION: rt::Global<sigaction> = rt::Global::zeroed();

/// We get SIGBUS on Mac sometimes.
pub static G_OLD_BUS_ACTION: rt::Global<sigaction> = rt::Global::zeroed();

/// Flag to indicate if the test handler should call the trap handler as a first
/// chance handler.
pub static G_USE_AS_FIRST_CHANCE_HANDLER: rt::Global<bool> = rt::Global::new(false);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrapHandlerStyle {
    /// The test uses the default trap handler of V8.
    Default = 0,
    /// The test installs the trap handler callback in its own test handler.
    Callback = 1,
}

impl TrapHandlerStyle {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Default as i32 || number > Self::Callback as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn print_trap_handler_test_param(ret: Ptr<string>, info: TestParamInfo<TrapHandlerStyle>) {
    match info.param {
        TrapHandlerStyle::Default => {
            *ret.m() = string::with_value(c"DefaultTrapHandler".p(), rt::zeroed!(allocator<i8>));
        }
        TrapHandlerStyle::Callback => {
            *ret.m() = string::with_value(c"Callback".p(), rt::zeroed!(allocator<i8>));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest {
    pub base_with_default_platform_mixin: TestWithPlatform,
    pub base_with_param_interface: WithParamInterface<TrapHandlerStyle>,
    /// The array buffer allocator and the isolate used in the tests.
    pub array_buffer_allocator: Ptr<ArrayBufferAllocator>,
    pub isolate: Ptr<Isolate>,
    /// The backing store used for testing the trap handler.
    pub backing_store: unique_ptr<BackingStore, default_delete<BackingStore>>,
    /// Address within the guard region of the wasm memory. Accessing this memory
    /// address causes a signal or exception.
    pub crash_address: usize,
    /// Buffer for generated code.
    pub buffer: unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>,
    /// Buffer for the code for the landing pad of the test handler.
    pub recovery_buffer: unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>,
}

rt::derives!(TrapHandlerTest, base_with_default_platform_mixin: TestWithPlatform);

impl TrapHandlerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        *rt::base_after!(self.p(), TestWithPlatform, WithParamInterface<TrapHandlerStyle>).m() =
            WithParamInterface::<TrapHandlerStyle>::new();
        self.m().vptr = Ptr::new(rt::table!(TRAP_HANDLER_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(TRAP_HANDLER_TEST_VTABLE, 1));
        self.m().backing_store = unique_ptr::<BackingStore, default_delete<BackingStore>>::new();
        self.m().buffer = unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::new();
        self.m().recovery_buffer = unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TRAP_HANDLER_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(TRAP_HANDLER_TEST_VTABLE, 1));
        self.recovery_buffer.destroy::<(), (), (), ()>();
        self.buffer.destroy::<(), (), (), ()>();
        self.backing_store.destroy::<(), (), (), ()>();
        rt::base_after!(self.p(), TestWithPlatform, WithParamInterface<TrapHandlerStyle>).destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn set_up(&self) {
        self.install_fallback_handler();
        // Set up the trap handler before allocating an isolate. Isolate allocation
        // registers the `WasmNull` unaccessible range with the trap handler *only*
        // if the trap handler is enabled at this point.
        self.setup_trap_handler(*WithParamInterface::<TrapHandlerStyle>::get_param());
        self.m().array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator;
        self.m().isolate = Isolate::make(create_params);
        check_not_null!(self.isolate, c"(isolate_) != nullptr");
        self.backing_store.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(BackingStore::allocate_wasm_memory(
                self.i_isolate(),
                1,
                1,
                WasmMemoryFlag::WasmMemory32,
                SharedFlag::new(false),
            ))
            .0,
        ));
        check_5!(self.backing_store, c"backing_store_");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_has_guard_regions(Ptr::to(
                        &mut self.backing_store.has_guard_regions()
                    )),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../test/unittests/wasm/trap-handler-native-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"backing_store_->has_guard_regions()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        104,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        // The allocated backing store ends with a guard page.
        self.m().crash_address = (self.backing_store.buffer_start().raw() as usize)
            .wrapping_add(self.backing_store.byte_length(MEMORY_ORDER_RELAXED))
            .wrapping_add(32);
        // Allocate a buffer for the generated code.
        self.buffer.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                get_random_mmap_addr(),
                JitPermission::MapAsJittable,
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn install_fallback_handler(&self) {
        // Set up a signal handler to recover from the expected crash.
        rt::local!(action, sigaction);
        *action.__sigaction_handler.sa_sigaction().m() =
            rt::c_callback(Some(Self::signal_handler_plain as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(action.sa_mask.p().raw());
        action.m().sa_flags = 4 | 0x08000000;
        // SIGSEGV happens for wasm oob memory accesses on Linux.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::sigaction(
                11i32,
                action.raw() as *mut rt::c_void,
                G_OLD_SEGV_ACTION.p().raw() as *mut rt::c_void
            )),
            i32,
            i32,
            c"0",
            c"sigaction(11, &action, &g_old_segv_action)",
            c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
            121
        );
        // SIGBUS happens for wasm oob memory accesses on macOS.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::sigaction(
                7i32,
                action.raw() as *mut rt::c_void,
                G_OLD_BUS_ACTION.p().raw() as *mut rt::c_void
            )),
            i32,
            i32,
            c"0",
            c"sigaction(7, &action, &g_old_bus_action)",
            c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
            123
        );
        // SIGFPE to simulate crashes which are not handled by the trap handler.
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut rt::sigaction(
                8i32,
                action.raw() as *mut rt::c_void,
                G_OLD_OTHER_ACTION.p().raw() as *mut rt::c_void
            )),
            i32,
            i32,
            c"0",
            c"sigaction(8, &action, &g_old_other_action)",
            c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
            126
        );
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        self.buffer.reset::<(), (), (), ()>(Ptr::null());
        self.recovery_buffer.reset::<(), (), (), ()>(Ptr::null());
        self.backing_store.reset::<(), (), (), ()>(Ptr::null());
        self.isolate.dispose();
        if !self.array_buffer_allocator.is_null() {
            self.array_buffer_allocator.delete();
        }
        // Clean up the trap handler
        remove_trap_handler();
        if !*G_TEST_HANDLER_EXECUTED.p() {
            // The test handler cleans up the signal handler setup in the test. If the
            // test handler was not called, we have to do the cleanup ourselves.
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut rt::sigaction(
                    11i32,
                    G_OLD_SEGV_ACTION.p().raw() as *mut rt::c_void,
                    ptr::null_mut::<rt::c_void>()
                )),
                i32,
                i32,
                c"0",
                c"sigaction(11, &g_old_segv_action, nullptr)",
                c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
                158
            );
            expect_eq!(
                Ptr::to(&mut 0),
                Ptr::to(&mut rt::sigaction(
                    7i32,
                    G_OLD_BUS_ACTION.p().raw() as *mut rt::c_void,
                    ptr::null_mut::<rt::c_void>()
                )),
                i32,
                i32,
                c"0",
                c"sigaction(7, &g_old_bus_action, nullptr)",
                c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
                159
            );
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut rt::sigaction(
                    8i32,
                    G_OLD_OTHER_ACTION.p().raw() as *mut rt::c_void,
                    ptr::null_mut::<rt::c_void>()
                )),
                i32,
                i32,
                c"0",
                c"sigaction(8, &g_old_other_action, nullptr)",
                c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
                161
            );
        }
    }

    #[inline]
    pub unsafe fn recovery_handler() {}

    #[inline]
    pub unsafe fn signal_handler(signal: i32, info: Ptr<siginfo_t>, context: Ptr<rt::c_void>) {
        if *G_USE_AS_FIRST_CHANCE_HANDLER.p() {
            if try_handle_web_assembly_trap_posix(signal, info, context) {
                return;
            }
        }
        // Reset the signal handler, to avoid that this signal handler is called
        // repeatedly.
        rt::sigaction(11i32, G_OLD_SEGV_ACTION.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
        rt::sigaction(8i32, G_OLD_OTHER_ACTION.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
        rt::sigaction(7i32, G_OLD_BUS_ACTION.p().raw() as *mut rt::c_void, ptr::null_mut::<rt::c_void>());
        *G_TEST_HANDLER_EXECUTED.p().m() = true;
        // Set the $rip to the recovery code.
        let uc = context.cast::<ucontext_t>();
        let recovery_handler: usize = rt::fn_address(Self::recovery_handler as unsafe fn());
        uc.m().uc_mcontext.gregs[REG_RIP as usize] = recovery_handler as i64;
    }

    pub unsafe fn signal_handler_plain(p0: i32, p1: *mut siginfo_t, p2: *mut rt::c_void) {
        Self::signal_handler(p0, Ptr::new(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn setup_trap_handler(&self, style: TrapHandlerStyle) {
        let use_default_handler = matches!(style, TrapHandlerStyle::Default);
        *G_USE_AS_FIRST_CHANCE_HANDLER.p().m() = !use_default_handler;
        check!(
            V8::enable_web_assembly_trap_handler(use_default_handler),
            c"v8::V8::EnableWebAssemblyTrapHandler(use_default_handler)"
        );
    }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.isolate.cast() }

    /// Execute the code in buffer.
    #[inline]
    pub unsafe fn execute_buffer(&self) {
        self.buffer.make_executable();
        GeneratedCode::<unsafe fn()>::call_void(
            Ptr::to(&mut GeneratedCode::<unsafe fn()>::from_address_void(
                self.i_isolate().raw(),
                self.buffer.start().raw() as usize,
            ))
            .raw(),
        );
        expect_false_2!(
            *G_TEST_HANDLER_EXECUTED.p(),
            c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
            c"g_test_handler_executed",
            265
        );
    }

    /// Execute the code in buffer. We expect a crash which we recover from in the
    /// test handler.
    #[inline]
    pub unsafe fn execute_expect_crash(&self, buffer: Ptr<TestingAssemblerBuffer>) {
        expect_false!(
            *G_TEST_HANDLER_EXECUTED.p(),
            c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
            c"g_test_handler_executed",
            272
        );
        buffer.make_executable();
        GeneratedCode::<unsafe fn()>::call_void(
            Ptr::to(&mut GeneratedCode::<unsafe fn()>::from_address_void(
                self.i_isolate().raw(),
                buffer.start().raw() as usize,
            ))
            .raw(),
        );
        expect_true!(
            *G_TEST_HANDLER_EXECUTED.p(),
            c"../../test/unittests/wasm/trap-handler-native-unittest.cc",
            c"g_test_handler_executed",
            277
        );
        *G_TEST_HANDLER_EXECUTED.p().m() = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestVtable {
    pub destroy: unsafe fn(*mut TrapHandlerTest),
    pub delete: unsafe fn(*mut TrapHandlerTest),
    pub set_up: unsafe fn(*mut TrapHandlerTest),
    pub tear_down: unsafe fn(*mut TrapHandlerTest),
    pub test_body: unsafe fn(*mut TrapHandlerTest),
    pub setup: unsafe fn(*mut TrapHandlerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRAP_HANDLER_TEST_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TrapHandlerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { (*p0).set_up() },
            tear_down: |p0| unsafe { (*p0).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TrapHandlerTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TrapHandlerTest, base_with_param_interface))
                    .cast::<TrapHandlerTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TrapHandlerTest, base_with_param_interface))
                    .cast::<TrapHandlerTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

// TODO(almuthanna): These tests were skipped because they cause a crash when
// they are ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

pub static LANDING_PAD: rt::Global<Option<unsafe fn()>> = rt::Global::new(None);

pub unsafe fn landing_pad_trampoline() { rt::known(*LANDING_PAD.p())(); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestTrapHandlerRecoveryTest {
    pub base: TrapHandlerTest,
}

rt::derives!(TrapHandlerTestTestTrapHandlerRecoveryTest, base: TrapHandlerTest);

impl TrapHandlerTestTestTrapHandlerRecoveryTest {
    pub unsafe fn test_body(&self) {
        // Test that the wasm trap handler can recover a memory access violation in
        // wasm code (we fake the wasm code and the access violation).
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                self.i_isolate(),
                Ptr::to(&mut AssemblerOptions {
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
                }),
                CodeObjectRequired::new(false),
                self.buffer.create_view()
            )
        );
        masm.move_usize(SCRATCH, self.crash_address, RelocInfoMode::NO_INFO);
        let crash_offset = masm.pc_offset() as u32;
        masm.testl::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct(SCRATCH, 0));
                *v
            },
            Immediate::new(1),
        );
        let recovery_offset = masm.pc_offset() as u32;
        masm.ret();
        let mut desc = CodeDesc::new();
        masm.get_code(Ptr::null(), desc.p());
        let mut protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        register_handler_data(desc.buffer.raw() as usize, desc.instr_size as usize, 1, protected_instruction.p());
        *LANDING_PAD.p().m() = rt::fn_from_address(self.buffer.start().offset(recovery_offset as isize).raw() as usize);
        set_landing_pad(rt::fn_address(landing_pad_trampoline as unsafe fn()));
        self.execute_buffer();
        set_landing_pad(0);
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = TrapHandlerTestTestTrapHandlerRecoveryTest::add_to_registry();
}

impl TrapHandlerTestTestTrapHandlerRecoveryTest {
    #[inline]
    pub unsafe fn destroy(&self) { TrapHandlerTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_trap_handler_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"TrapHandlerTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        312,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"TrapHandlerTest".p(),
                c"TestTrapHandlerRecovery".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>())
                        .cast::<TestMetaFactory<Self, TrapHandlerStyle>>(),
                    TestMetaFactory::<Self, TrapHandlerStyle>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        312,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TrapHandlerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestTrapHandlerRecoveryTestVtable {
    pub destroy: unsafe fn(*mut TrapHandlerTestTestTrapHandlerRecoveryTest),
    pub delete: unsafe fn(*mut TrapHandlerTestTestTrapHandlerRecoveryTest),
    pub set_up: unsafe fn(*mut TrapHandlerTestTestTrapHandlerRecoveryTest),
    pub tear_down: unsafe fn(*mut TrapHandlerTestTestTrapHandlerRecoveryTest),
    pub test_body: unsafe fn(*mut TrapHandlerTestTestTrapHandlerRecoveryTest),
    pub setup: unsafe fn(*mut TrapHandlerTestTestTrapHandlerRecoveryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTestTestTrapHandlerRecoveryTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TrapHandlerTestTestTrapHandlerRecoveryTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TrapHandlerTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TrapHandlerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TrapHandlerTestTestTrapHandlerRecoveryTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TrapHandlerTestTestTrapHandlerRecoveryTest, base.base_with_param_interface))
                    .cast::<TrapHandlerTestTestTrapHandlerRecoveryTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TrapHandlerTestTestTrapHandlerRecoveryTest, base.base_with_param_interface))
                    .cast::<TrapHandlerTestTestTrapHandlerRecoveryTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTestTestTrapHandlerRecoveryTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestReleaseHandlerDataTest {
    pub base: TrapHandlerTest,
}

rt::derives!(TrapHandlerTestTestReleaseHandlerDataTest, base: TrapHandlerTest);

impl TrapHandlerTestTestReleaseHandlerDataTest {
    pub unsafe fn test_body(&self) {
        // Test that after we release handler data in the trap handler, it cannot
        // recover from the specific memory access violation anymore.
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                self.i_isolate(),
                Ptr::to(&mut AssemblerOptions {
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
                }),
                CodeObjectRequired::new(false),
                self.buffer.create_view()
            )
        );
        masm.move_usize(SCRATCH, self.crash_address, RelocInfoMode::NO_INFO);
        let crash_offset = masm.pc_offset() as u32;
        masm.testl::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct(SCRATCH, 0));
                *v
            },
            Immediate::new(1),
        );
        let recovery_offset = masm.pc_offset() as u32;
        masm.ret();
        let mut desc = CodeDesc::new();
        masm.get_code(Ptr::null(), desc.p());
        let mut protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        let handler_id =
            register_handler_data(desc.buffer.raw() as usize, desc.instr_size as usize, 1, protected_instruction.p());
        *LANDING_PAD.p().m() = rt::fn_from_address(self.buffer.start().offset(recovery_offset as isize).raw() as usize);
        set_landing_pad(rt::fn_address(landing_pad_trampoline as unsafe fn()));
        self.execute_buffer();
        // Deregister from the trap handler. The trap handler should not do the
        // recovery now.
        release_handler_data(handler_id);
        self.execute_expect_crash(self.buffer.get());
        set_landing_pad(0);
    }
}

pub static TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_trap_handler_test_test_release_handler_data_test_gtest_registering_dummy() {
    *TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        TrapHandlerTestTestReleaseHandlerDataTest::add_to_registry();
}

impl TrapHandlerTestTestReleaseHandlerDataTest {
    #[inline]
    pub unsafe fn destroy(&self) { TrapHandlerTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_trap_handler_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"TrapHandlerTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        362,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"TrapHandlerTest".p(),
                c"TestReleaseHandlerData".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>())
                        .cast::<TestMetaFactory<Self, TrapHandlerStyle>>(),
                    TestMetaFactory::<Self, TrapHandlerStyle>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        362,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TrapHandlerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestReleaseHandlerDataTestVtable {
    pub destroy: unsafe fn(*mut TrapHandlerTestTestReleaseHandlerDataTest),
    pub delete: unsafe fn(*mut TrapHandlerTestTestReleaseHandlerDataTest),
    pub set_up: unsafe fn(*mut TrapHandlerTestTestReleaseHandlerDataTest),
    pub tear_down: unsafe fn(*mut TrapHandlerTestTestReleaseHandlerDataTest),
    pub test_body: unsafe fn(*mut TrapHandlerTestTestReleaseHandlerDataTest),
    pub setup: unsafe fn(*mut TrapHandlerTestTestReleaseHandlerDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTestTestReleaseHandlerDataTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TrapHandlerTestTestReleaseHandlerDataTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TrapHandlerTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TrapHandlerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TrapHandlerTestTestReleaseHandlerDataTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TrapHandlerTestTestReleaseHandlerDataTest, base.base_with_param_interface))
                    .cast::<TrapHandlerTestTestReleaseHandlerDataTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TrapHandlerTestTestReleaseHandlerDataTest, base.base_with_param_interface))
                    .cast::<TrapHandlerTestTestReleaseHandlerDataTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTestTestReleaseHandlerDataTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest {
    pub base: TrapHandlerTest,
}

rt::derives!(TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest, base: TrapHandlerTest);

impl TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest {
    pub unsafe fn test_body(&self) {
        // Test that if the crash in wasm happened at an instruction which is not
        // protected, then the trap handler does not handle it.
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                self.i_isolate(),
                Ptr::to(&mut AssemblerOptions {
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
                }),
                CodeObjectRequired::new(false),
                self.buffer.create_view()
            )
        );
        let no_crash_offset = masm.pc_offset() as u32;
        masm.move_usize(SCRATCH, self.crash_address, RelocInfoMode::NO_INFO);
        masm.testl::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct(SCRATCH, 0));
                *v
            },
            Immediate::new(1),
        );
        masm.ret();
        let mut desc = CodeDesc::new();
        masm.get_code(Ptr::null(), desc.p());
        let mut protected_instruction = TrappingInstructionData { instr_offset: no_crash_offset };
        register_handler_data(desc.buffer.raw() as usize, desc.instr_size as usize, 1, protected_instruction.p());
        self.execute_expect_crash(self.buffer.get());
    }
}

pub static TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_trap_handler_test_test_crash_in_wasm_no_protected_instruction_test_gtest_registering_dummy() {
    *TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest::add_to_registry();
}

impl TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest {
    #[inline]
    pub unsafe fn destroy(&self) { TrapHandlerTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_trap_handler_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"TrapHandlerTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        418,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"TrapHandlerTest".p(),
                c"TestCrashInWasmNoProtectedInstruction".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>())
                        .cast::<TestMetaFactory<Self, TrapHandlerStyle>>(),
                    TestMetaFactory::<Self, TrapHandlerStyle>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        418,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TrapHandlerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestCrashInWasmNoProtectedInstructionTestVtable {
    pub destroy: unsafe fn(*mut TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest),
    pub delete: unsafe fn(*mut TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest),
    pub set_up: unsafe fn(*mut TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest),
    pub tear_down: unsafe fn(*mut TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest),
    pub test_body: unsafe fn(*mut TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest),
    pub setup:
        unsafe fn(*mut TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TrapHandlerTestTestCrashInWasmNoProtectedInstructionTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TrapHandlerTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TrapHandlerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
                        base.base_with_param_interface
                    ))
                    .cast::<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
                        base.base_with_param_interface
                    ))
                    .cast::<TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestCrashInWasmWrongCrashTypeTest {
    pub base: TrapHandlerTest,
}

rt::derives!(TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, base: TrapHandlerTest);

impl TrapHandlerTestTestCrashInWasmWrongCrashTypeTest {
    pub unsafe fn test_body(&self) {
        // Test that if the crash reason is not a memory access violation, then the
        // wasm trap handler does not handle it.
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                self.i_isolate(),
                Ptr::to(&mut AssemblerOptions {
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
                }),
                CodeObjectRequired::new(false),
                self.buffer.create_view()
            )
        );
        masm.xorq_register::<Register>(SCRATCH, SCRATCH);
        let crash_offset = masm.pc_offset() as u32;
        masm.divq(SCRATCH);
        masm.ret();
        let mut desc = CodeDesc::new();
        masm.get_code(Ptr::null(), desc.p());
        let mut protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        register_handler_data(desc.buffer.raw() as usize, desc.instr_size as usize, 1, protected_instruction.p());
        // On Posix, the V8 default trap handler does not register for SIGFPE,
        // therefore the thread-in-wasm flag is never reset in this test. We
        // therefore do not check the value of this flag.
        let check_wasm_flag =
            !matches!(*WithParamInterface::<TrapHandlerStyle>::get_param(), TrapHandlerStyle::Default);
        self.execute_expect_crash(self.buffer.get());
    }
}

pub static TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_trap_handler_test_test_crash_in_wasm_wrong_crash_type_test_gtest_registering_dummy() {
    *TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_GTEST_REGISTERING_DUMMY.p().m() =
        TrapHandlerTestTestCrashInWasmWrongCrashTypeTest::add_to_registry();
}

impl TrapHandlerTestTestCrashInWasmWrongCrashTypeTest {
    #[inline]
    pub unsafe fn destroy(&self) { TrapHandlerTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_trap_handler_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"TrapHandlerTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        459,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"TrapHandlerTest".p(),
                c"TestCrashInWasmWrongCrashType".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>())
                        .cast::<TestMetaFactory<Self, TrapHandlerStyle>>(),
                    TestMetaFactory::<Self, TrapHandlerStyle>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        459,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TrapHandlerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE, 1));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestCrashInWasmWrongCrashTypeTestVtable {
    pub destroy: unsafe fn(*mut TrapHandlerTestTestCrashInWasmWrongCrashTypeTest),
    pub delete: unsafe fn(*mut TrapHandlerTestTestCrashInWasmWrongCrashTypeTest),
    pub set_up: unsafe fn(*mut TrapHandlerTestTestCrashInWasmWrongCrashTypeTest),
    pub tear_down: unsafe fn(*mut TrapHandlerTestTestCrashInWasmWrongCrashTypeTest),
    pub test_body: unsafe fn(*mut TrapHandlerTestTestCrashInWasmWrongCrashTypeTest),
    pub setup: unsafe fn(*mut TrapHandlerTestTestCrashInWasmWrongCrashTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTestTestCrashInWasmWrongCrashTypeTestVtable>,
    rt::VTable<WithParamInterfaceVtable<TrapHandlerStyle>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TrapHandlerTestTestCrashInWasmWrongCrashTypeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut TrapHandlerTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut TrapHandlerTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, base.base_with_param_interface))
                    .cast::<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(TrapHandlerTestTestCrashInWasmWrongCrashTypeTest, base.base_with_param_interface))
                    .cast::<TrapHandlerTestTestCrashInWasmWrongCrashTypeTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            TrapHandlerTestTestCrashInWasmWrongCrashTypeTest,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_traps_trap_handler_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<TrapHandlerStyle>,
) {
    gtest_traps_trap_handler_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_traps_trap_handler_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<TrapHandlerStyle>>,
) {
    always_false();
    print_trap_handler_test_param(ret, *info);
}

pub unsafe fn gtest_traps_trap_handler_test_eval_generator_plain(p0: *mut ParamGenerator<TrapHandlerStyle>) {
    gtest_traps_trap_handler_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_traps_trap_handler_test_eval_generator_(ret: Ptr<ParamGenerator<TrapHandlerStyle>>) {
    values_with_2_args(TrapHandlerStyle::Default, TrapHandlerStyle::Callback).to_param_generator(ret);
}

pub static GTEST_TRAPS_TRAP_HANDLER_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_traps_trap_handler_test_dummy() {
    *GTEST_TRAPS_TRAP_HANDLER_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_trap_handler_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"TrapHandlerTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        522,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(&mut rt::scoped(string::with_value(c"Traps".p(), rt::zeroed!(allocator<i8>))).0),
                Some(gtest_traps_trap_handler_test_eval_generator_plain),
                Some(gtest_traps_trap_handler_test_eval_generate_name_plain),
                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".p(),
                522,
            )
    };
}
