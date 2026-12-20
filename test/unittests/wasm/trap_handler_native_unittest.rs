// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/trap-handler-native-unittest.cc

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
use crate::src::base::logging::{check, check_not_null, v8_fatal};
use crate::src::base::strong_alias::{CodeObjectRequired, SharedFlag};
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate, Operand};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{R10, Register};
use crate::src::execution::isolate;
use crate::src::execution::local_isolate::LocalIsolate;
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
    AssertHelper, EqHelper, Test, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterfaceVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::values;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FlatTuple, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, ValueArray,
};
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
use rt::offset_of;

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

pub unsafe fn print_trap_handler_test_param(ret: *mut string, info: TestParamInfo<TrapHandlerStyle>) {
    match info.param {
        TrapHandlerStyle::Default => {
            *ret = string::with_s(c"DefaultTrapHandler".as_ptr(), rt::zeroed!(allocator<i8>));
        }
        TrapHandlerStyle::Callback => {
            *ret = string::with_s(c"Callback".as_ptr(), rt::zeroed!(allocator<i8>));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest {
    pub base_with_default_platform_mixin: TestWithPlatform,
    pub base_with_param_interface: WithParamInterface<TrapHandlerStyle>,
    /// The array buffer allocator and the isolate used in the tests.
    pub array_buffer_allocator: *mut ArrayBufferAllocator,
    pub isolate: *mut Isolate,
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

impl TrapHandlerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        *rt::base_after::<TestWithPlatform, _, WithParamInterface<TrapHandlerStyle>>(this) =
            WithParamInterface::<TrapHandlerStyle>::new();
        (*this).base_with_default_platform_mixin.base.vptr = rt::table!(TRAP_HANDLER_TEST_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(TRAP_HANDLER_TEST_VTABLE, 1);
        (*this).backing_store = unique_ptr::<BackingStore, default_delete<BackingStore>>::new();
        (*this).buffer = unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::new();
        (*this).recovery_buffer = unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_with_default_platform_mixin.base.vptr = rt::table!(TRAP_HANDLER_TEST_VTABLE);
        (*this).base_with_param_interface.vptr = rt::table!(TRAP_HANDLER_TEST_VTABLE, 1);
        unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::destroy::<(), (), ()>(
            &raw mut (*this).recovery_buffer,
        );
        unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::destroy::<(), (), ()>(
            &raw mut (*this).buffer,
        );
        unique_ptr::<BackingStore, default_delete<BackingStore>>::destroy_2::<()>(&raw mut (*this).backing_store);
        WithParamInterface::<TrapHandlerStyle>::destroy(rt::base_after::<TestWithPlatform, _, _>(this));
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        Self::install_fallback_handler(this);
        // Set up the trap handler before allocating an isolate. Isolate allocation
        // registers the `WasmNull` unaccessible range with the trap handler *only*
        // if the trap handler is enabled at this point.
        Self::setup_trap_handler(this, *WithParamInterface::<TrapHandlerStyle>::get_param());
        (*this).array_buffer_allocator = ArrayBufferAllocator::new_default_allocator();
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = (*this).array_buffer_allocator;
        (*this).isolate = Isolate::make(create_params);
        check_not_null!((*this).isolate, c"(isolate_) != nullptr");
        unique_ptr::<BackingStore, default_delete<BackingStore>>::assign_move_unique_ptr(
            &raw mut (*this).backing_store,
            &mut rt::scoped(BackingStore::allocate_wasm_memory(
                Self::i_isolate(this),
                1,
                1,
                WasmMemoryFlag::WasmMemory32,
                SharedFlag::new(false),
            ))
            .0,
        );
        rt::check!((*this).backing_store.to_bool(), v8_fatal, c"backing_store_");
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_has_guard_regions(&mut BackingStore::has_guard_regions(
                        (*this).backing_store.arrow()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/trap-handler-native-unittest.cc"),
                        104,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"backing_store_->has_guard_regions()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // The allocated backing store ends with a guard page.
        (*this).crash_address = (BackingStore::buffer_start((*this).backing_store.arrow()) as usize)
            .wrapping_add(BackingStore::byte_length((*this).backing_store.arrow(), MEMORY_ORDER_RELAXED))
            .wrapping_add(32);
        // Allocate a buffer for the generated code.
        unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::assign_move::<(), (), ()>(
            &raw mut (*this).buffer,
            &mut rt::scoped(allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                get_random_mmap_addr(),
                JitPermission::MapAsJittable,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn install_fallback_handler(this: *mut Self) {
        // Set up a signal handler to recover from the expected crash.
        rt::local!(action, sigaction);
        *(*action).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::signal_handler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*action).sa_mask);
        (*action).sa_flags = 4 | 0x08000000;
        // SIGSEGV happens for wasm oob memory accesses on Linux.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"sigaction(11, &action, &g_old_segv_action)".as_ptr(),
                &0,
                &rt::sigaction(11i32, action as *const rt::c_void, G_OLD_SEGV_ACTION.p() as *mut rt::c_void),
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
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // SIGBUS happens for wasm oob memory accesses on macOS.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"sigaction(7, &action, &g_old_bus_action)".as_ptr(),
                &0,
                &rt::sigaction(7i32, action as *const rt::c_void, G_OLD_BUS_ACTION.p() as *mut rt::c_void),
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
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // SIGFPE to simulate crashes which are not handled by the trap handler.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"sigaction(8, &action, &g_old_other_action)".as_ptr(),
                &0,
                &rt::sigaction(8i32, action as *const rt::c_void, G_OLD_OTHER_ACTION.p() as *mut rt::c_void),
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
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).buffer,
            std::ptr::null_mut::<TestingAssemblerBuffer>(),
        );
        unique_ptr::<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).recovery_buffer,
            std::ptr::null_mut::<TestingAssemblerBuffer>(),
        );
        unique_ptr::<BackingStore, default_delete<BackingStore>>::reset::<()>(
            &raw mut (*this).backing_store,
            std::ptr::null_mut::<BackingStore>(),
        );
        Isolate::dispose((*this).isolate);
        if !(*this).array_buffer_allocator.is_null() {
            ArrayBufferAllocator::delete((*this).array_buffer_allocator);
        }
        // Clean up the trap handler
        remove_trap_handler();
        if !*G_TEST_HANDLER_EXECUTED.p() {
            // The test handler cleans up the signal handler setup in the test. If the
            // test handler was not called, we have to do the cleanup ourselves.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"sigaction(11, &g_old_segv_action, nullptr)".as_ptr(),
                    &0,
                    &rt::sigaction(
                        11i32,
                        G_OLD_SEGV_ACTION.p() as *const rt::c_void,
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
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
                            c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            158,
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
                    c"0".as_ptr(),
                    c"sigaction(7, &g_old_bus_action, nullptr)".as_ptr(),
                    &0,
                    &rt::sigaction(7i32, G_OLD_BUS_ACTION.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>()),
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
                            c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            159,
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
                    c"0".as_ptr(),
                    c"sigaction(8, &g_old_other_action, nullptr)".as_ptr(),
                    &0,
                    &rt::sigaction(
                        8i32,
                        G_OLD_OTHER_ACTION.p() as *const rt::c_void,
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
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
                            c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            161,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn recovery_handler() {}

    #[inline]
    pub unsafe fn signal_handler(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {
        if *G_USE_AS_FIRST_CHANCE_HANDLER.p() {
            if try_handle_web_assembly_trap_posix(signal, info, context) {
                return;
            }
        }
        // Reset the signal handler, to avoid that this signal handler is called
        // repeatedly.
        rt::sigaction(11i32, G_OLD_SEGV_ACTION.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
        rt::sigaction(8i32, G_OLD_OTHER_ACTION.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
        rt::sigaction(7i32, G_OLD_BUS_ACTION.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
        *G_TEST_HANDLER_EXECUTED.p() = true;
        // Set the $rip to the recovery code.
        let uc = context as *mut ucontext_t;
        let recovery_handler: usize = rt::fn_address(Self::recovery_handler as unsafe fn());
        (*uc).uc_mcontext.gregs[REG_RIP as usize] = recovery_handler as i64;
    }

    #[inline]
    pub unsafe fn setup_trap_handler(this: *mut Self, style: TrapHandlerStyle) {
        let use_default_handler = matches!(style, TrapHandlerStyle::Default);
        *G_USE_AS_FIRST_CHANCE_HANDLER.p() = !use_default_handler;
        check!(
            V8::enable_web_assembly_trap_handler(use_default_handler),
            c"v8::V8::EnableWebAssemblyTrapHandler(use_default_handler)"
        );
    }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }

    /// Execute the code in buffer.
    #[inline]
    pub unsafe fn execute_buffer(this: *mut Self) {
        TestingAssemblerBuffer::make_executable((*this).buffer.arrow());
        GeneratedCode::<unsafe fn()>::call_void(&mut GeneratedCode::<unsafe fn()>::from_address_void(
            Self::i_isolate(this),
            TestingAssemblerBuffer::start((*this).buffer.arrow()) as usize,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*G_TEST_HANDLER_EXECUTED.p()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/trap-handler-native-unittest.cc"),
                        265,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_test_handler_executed".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }

    /// Execute the code in buffer. We expect a crash which we recover from in the
    /// test handler.
    #[inline]
    pub unsafe fn execute_expect_crash(this: *mut Self, buffer: *mut TestingAssemblerBuffer) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*G_TEST_HANDLER_EXECUTED.p()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/trap-handler-native-unittest.cc"),
                        272,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_test_handler_executed".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        TestingAssemblerBuffer::make_executable(buffer);
        GeneratedCode::<unsafe fn()>::call_void(&mut GeneratedCode::<unsafe fn()>::from_address_void(
            Self::i_isolate(this),
            TestingAssemblerBuffer::start(buffer) as usize,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(*G_TEST_HANDLER_EXECUTED.p()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/wasm/trap-handler-native-unittest.cc"),
                        277,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_test_handler_executed".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *G_TEST_HANDLER_EXECUTED.p() = false;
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
        type_info: std::ptr::null(),
        slots: TrapHandlerTestVtable {
            destroy: TrapHandlerTest::destroy,
            delete: |p0| unsafe {
                TrapHandlerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: TrapHandlerTest::set_up,
            tear_down: TrapHandlerTest::tear_down,
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TrapHandlerTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                TrapHandlerTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(TrapHandlerTest, base_with_param_interface)) as *mut TrapHandlerTest
                )
            },
            delete: |p0| unsafe {
                TrapHandlerTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(TrapHandlerTest, base_with_param_interface)) as *mut TrapHandlerTest
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TrapHandlerTest, base_with_param_interface)) as *mut rt::c_void
                );
            },
            _of: std::marker::PhantomData,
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

impl TrapHandlerTestTestTrapHandlerRecoveryTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that the wasm trap handler can recover a memory access violation in
        // wasm code (we fake the wasm code and the access violation).
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                TrapHandlerTest::i_isolate(this as *const TrapHandlerTest),
                &AssemblerOptions {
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
                TestingAssemblerBuffer::create_view((*this).base.buffer.arrow())
            )
        );
        MacroAssembler::move_usize(masm, SCRATCH, (*this).base.crash_address, RelocInfoMode::NO_INFO);
        let crash_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        Assembler::testl::<Operand, Immediate>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(SCRATCH, 0));
                *v
            },
            Immediate::new(1),
        );
        let recovery_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        MacroAssembler::ret(masm);
        let mut desc = CodeDesc::new();
        Assembler::get_code(masm as *mut Assembler, std::ptr::null_mut::<LocalIsolate>(), &raw mut desc);
        let protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        register_handler_data(desc.buffer as usize, desc.instr_size as usize, 1, &raw const protected_instruction);
        *LANDING_PAD.p() = rt::fn_from_address(
            TestingAssemblerBuffer::start((*this).base.buffer.arrow()).offset(recovery_offset as isize) as usize,
        );
        set_landing_pad(rt::fn_address(landing_pad_trampoline as unsafe fn()));
        TrapHandlerTest::execute_buffer(this as *mut TrapHandlerTest);
        set_landing_pad(0);
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = TrapHandlerTestTestTrapHandlerRecoveryTest::add_to_registry();
}

impl TrapHandlerTestTestTrapHandlerRecoveryTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TrapHandlerTest::destroy(this as *mut TrapHandlerTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_trap_handler_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    312,
                ))
                .0,
            ),
            c"TrapHandlerTest".as_ptr(),
            c"TestTrapHandlerRecovery".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>())
                    as *mut TestMetaFactory<Self, TrapHandlerStyle>,
                TestMetaFactory::<Self, TrapHandlerStyle>::new(),
            ) as *mut TestMetaFactoryBase<TrapHandlerStyle>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                312,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TrapHandlerTest::construct(this as *mut TrapHandlerTest);
        *(this as *mut *const rt::Table) = rt::table!(TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(TRAP_HANDLER_TEST_TEST_TRAP_HANDLER_RECOVERY_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: TrapHandlerTestTestTrapHandlerRecoveryTestVtable {
            destroy: TrapHandlerTestTestTrapHandlerRecoveryTest::destroy,
            delete: |p0| unsafe {
                TrapHandlerTestTestTrapHandlerRecoveryTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { TrapHandlerTest::set_up(p0 as *mut TrapHandlerTest) },
            tear_down: |p0| unsafe { TrapHandlerTest::tear_down(p0 as *mut TrapHandlerTest) },
            test_body: TrapHandlerTestTestTrapHandlerRecoveryTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TrapHandlerTestTestTrapHandlerRecoveryTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                TrapHandlerTestTestTrapHandlerRecoveryTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTestTestTrapHandlerRecoveryTest, base.base_with_param_interface))
                        as *mut TrapHandlerTestTestTrapHandlerRecoveryTest,
                )
            },
            delete: |p0| unsafe {
                TrapHandlerTestTestTrapHandlerRecoveryTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTestTestTrapHandlerRecoveryTest, base.base_with_param_interface))
                        as *mut TrapHandlerTestTestTrapHandlerRecoveryTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTestTestTrapHandlerRecoveryTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestReleaseHandlerDataTest {
    pub base: TrapHandlerTest,
}

impl TrapHandlerTestTestReleaseHandlerDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that after we release handler data in the trap handler, it cannot
        // recover from the specific memory access violation anymore.
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                TrapHandlerTest::i_isolate(this as *const TrapHandlerTest),
                &AssemblerOptions {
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
                TestingAssemblerBuffer::create_view((*this).base.buffer.arrow())
            )
        );
        MacroAssembler::move_usize(masm, SCRATCH, (*this).base.crash_address, RelocInfoMode::NO_INFO);
        let crash_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        Assembler::testl::<Operand, Immediate>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(SCRATCH, 0));
                *v
            },
            Immediate::new(1),
        );
        let recovery_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        MacroAssembler::ret(masm);
        let mut desc = CodeDesc::new();
        Assembler::get_code(masm as *mut Assembler, std::ptr::null_mut::<LocalIsolate>(), &raw mut desc);
        let protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        let handler_id =
            register_handler_data(desc.buffer as usize, desc.instr_size as usize, 1, &raw const protected_instruction);
        *LANDING_PAD.p() = rt::fn_from_address(
            TestingAssemblerBuffer::start((*this).base.buffer.arrow()).offset(recovery_offset as isize) as usize,
        );
        set_landing_pad(rt::fn_address(landing_pad_trampoline as unsafe fn()));
        TrapHandlerTest::execute_buffer(this as *mut TrapHandlerTest);
        // Deregister from the trap handler. The trap handler should not do the
        // recovery now.
        release_handler_data(handler_id);
        TrapHandlerTest::execute_expect_crash(this as *mut TrapHandlerTest, (*this).base.buffer.get());
        set_landing_pad(0);
    }
}

pub static TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_trap_handler_test_test_release_handler_data_test_gtest_registering_dummy() {
    *TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_GTEST_REGISTERING_DUMMY.p() =
        TrapHandlerTestTestReleaseHandlerDataTest::add_to_registry();
}

impl TrapHandlerTestTestReleaseHandlerDataTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TrapHandlerTest::destroy(this as *mut TrapHandlerTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_trap_handler_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    362,
                ))
                .0,
            ),
            c"TrapHandlerTest".as_ptr(),
            c"TestReleaseHandlerData".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>())
                    as *mut TestMetaFactory<Self, TrapHandlerStyle>,
                TestMetaFactory::<Self, TrapHandlerStyle>::new(),
            ) as *mut TestMetaFactoryBase<TrapHandlerStyle>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                362,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TrapHandlerTest::construct(this as *mut TrapHandlerTest);
        *(this as *mut *const rt::Table) = rt::table!(TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(TRAP_HANDLER_TEST_TEST_RELEASE_HANDLER_DATA_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: TrapHandlerTestTestReleaseHandlerDataTestVtable {
            destroy: TrapHandlerTestTestReleaseHandlerDataTest::destroy,
            delete: |p0| unsafe {
                TrapHandlerTestTestReleaseHandlerDataTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { TrapHandlerTest::set_up(p0 as *mut TrapHandlerTest) },
            tear_down: |p0| unsafe { TrapHandlerTest::tear_down(p0 as *mut TrapHandlerTest) },
            test_body: TrapHandlerTestTestReleaseHandlerDataTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TrapHandlerTestTestReleaseHandlerDataTest, base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                TrapHandlerTestTestReleaseHandlerDataTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTestTestReleaseHandlerDataTest, base.base_with_param_interface))
                        as *mut TrapHandlerTestTestReleaseHandlerDataTest,
                )
            },
            delete: |p0| unsafe {
                TrapHandlerTestTestReleaseHandlerDataTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTestTestReleaseHandlerDataTest, base.base_with_param_interface))
                        as *mut TrapHandlerTestTestReleaseHandlerDataTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(TrapHandlerTestTestReleaseHandlerDataTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest {
    pub base: TrapHandlerTest,
}

impl TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that if the crash in wasm happened at an instruction which is not
        // protected, then the trap handler does not handle it.
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                TrapHandlerTest::i_isolate(this as *const TrapHandlerTest),
                &AssemblerOptions {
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
                TestingAssemblerBuffer::create_view((*this).base.buffer.arrow())
            )
        );
        let no_crash_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        MacroAssembler::move_usize(masm, SCRATCH, (*this).base.crash_address, RelocInfoMode::NO_INFO);
        Assembler::testl::<Operand, Immediate>(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(SCRATCH, 0));
                *v
            },
            Immediate::new(1),
        );
        MacroAssembler::ret(masm);
        let mut desc = CodeDesc::new();
        Assembler::get_code(masm as *mut Assembler, std::ptr::null_mut::<LocalIsolate>(), &raw mut desc);
        let protected_instruction = TrappingInstructionData { instr_offset: no_crash_offset };
        register_handler_data(desc.buffer as usize, desc.instr_size as usize, 1, &raw const protected_instruction);
        TrapHandlerTest::execute_expect_crash(this as *mut TrapHandlerTest, (*this).base.buffer.get());
    }
}

pub static TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_trap_handler_test_test_crash_in_wasm_no_protected_instruction_test_gtest_registering_dummy() {
    *TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_GTEST_REGISTERING_DUMMY.p() =
        TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest::add_to_registry();
}

impl TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TrapHandlerTest::destroy(this as *mut TrapHandlerTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_trap_handler_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    418,
                ))
                .0,
            ),
            c"TrapHandlerTest".as_ptr(),
            c"TestCrashInWasmNoProtectedInstruction".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>())
                    as *mut TestMetaFactory<Self, TrapHandlerStyle>,
                TestMetaFactory::<Self, TrapHandlerStyle>::new(),
            ) as *mut TestMetaFactoryBase<TrapHandlerStyle>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                418,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TrapHandlerTest::construct(this as *mut TrapHandlerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_NO_PROTECTED_INSTRUCTION_TEST_VTABLE, 1);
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
        type_info: std::ptr::null(),
        slots: TrapHandlerTestTestCrashInWasmNoProtectedInstructionTestVtable {
            destroy: TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest::destroy,
            delete: |p0| unsafe {
                TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { TrapHandlerTest::set_up(p0 as *mut TrapHandlerTest) },
            tear_down: |p0| unsafe { TrapHandlerTest::tear_down(p0 as *mut TrapHandlerTest) },
            test_body: TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
            destroy: |p0| unsafe {
                TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest::destroy((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
                    base.base_with_param_interface
                ))
                    as *mut TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest)
            },
            delete: |p0| unsafe {
                TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest::destroy((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
                    base.base_with_param_interface
                ))
                    as *mut TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTestTestCrashInWasmNoProtectedInstructionTest,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTestTestCrashInWasmWrongCrashTypeTest {
    pub base: TrapHandlerTest,
}

impl TrapHandlerTestTestCrashInWasmWrongCrashTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test that if the crash reason is not a memory access violation, then the
        // wasm trap handler does not handle it.
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                TrapHandlerTest::i_isolate(this as *const TrapHandlerTest),
                &AssemblerOptions {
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
                TestingAssemblerBuffer::create_view((*this).base.buffer.arrow())
            )
        );
        Assembler::xorq_register::<Register>(masm as *mut Assembler, SCRATCH, SCRATCH);
        let crash_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        Assembler::divq(masm as *mut Assembler, SCRATCH);
        MacroAssembler::ret(masm);
        let mut desc = CodeDesc::new();
        Assembler::get_code(masm as *mut Assembler, std::ptr::null_mut::<LocalIsolate>(), &raw mut desc);
        let protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        register_handler_data(desc.buffer as usize, desc.instr_size as usize, 1, &raw const protected_instruction);
        // On Posix, the V8 default trap handler does not register for SIGFPE,
        // therefore the thread-in-wasm flag is never reset in this test. We
        // therefore do not check the value of this flag.
        let check_wasm_flag =
            !matches!(*WithParamInterface::<TrapHandlerStyle>::get_param(), TrapHandlerStyle::Default);
        TrapHandlerTest::execute_expect_crash(this as *mut TrapHandlerTest, (*this).base.buffer.get());
    }
}

pub static TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_GTEST_REGISTERING_DUMMY: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_trap_handler_test_test_crash_in_wasm_wrong_crash_type_test_gtest_registering_dummy() {
    *TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_GTEST_REGISTERING_DUMMY.p() =
        TrapHandlerTestTestCrashInWasmWrongCrashTypeTest::add_to_registry();
}

impl TrapHandlerTestTestCrashInWasmWrongCrashTypeTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TrapHandlerTest::destroy(this as *mut TrapHandlerTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::add_test_pattern(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_trap_handler_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    459,
                ))
                .0,
            ),
            c"TrapHandlerTest".as_ptr(),
            c"TestCrashInWasmWrongCrashType".as_ptr(),
            rt::new_at(
                rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>())
                    as *mut TestMetaFactory<Self, TrapHandlerStyle>,
                TestMetaFactory::<Self, TrapHandlerStyle>::new(),
            ) as *mut TestMetaFactoryBase<TrapHandlerStyle>,
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                459,
            ))
            .0,
        );
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TrapHandlerTest::construct(this as *mut TrapHandlerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(TRAP_HANDLER_TEST_TEST_CRASH_IN_WASM_WRONG_CRASH_TYPE_TEST_VTABLE, 1);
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
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TrapHandlerTestTestCrashInWasmWrongCrashTypeTestVtable {
                destroy: TrapHandlerTestTestCrashInWasmWrongCrashTypeTest::destroy,
                delete: |p0| unsafe {
                    TrapHandlerTestTestCrashInWasmWrongCrashTypeTest::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { TrapHandlerTest::set_up(p0 as *mut TrapHandlerTest) },
                tear_down: |p0| unsafe { TrapHandlerTest::tear_down(p0 as *mut TrapHandlerTest) },
                test_body: TrapHandlerTestTestCrashInWasmWrongCrashTypeTest::test_body,
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(
                TrapHandlerTestTestCrashInWasmWrongCrashTypeTest,
                base.base_with_param_interface
            ) as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterfaceVtable::<TrapHandlerStyle> {
                destroy: |p0| unsafe {
                    TrapHandlerTestTestCrashInWasmWrongCrashTypeTest::destroy((p0 as *mut u8).sub(offset_of!(
                        TrapHandlerTestTestCrashInWasmWrongCrashTypeTest,
                        base.base_with_param_interface
                    ))
                        as *mut TrapHandlerTestTestCrashInWasmWrongCrashTypeTest)
                },
                delete: |p0| unsafe {
                    TrapHandlerTestTestCrashInWasmWrongCrashTypeTest::destroy((p0 as *mut u8).sub(offset_of!(
                        TrapHandlerTestTestCrashInWasmWrongCrashTypeTest,
                        base.base_with_param_interface
                    ))
                        as *mut TrapHandlerTestTestCrashInWasmWrongCrashTypeTest);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        TrapHandlerTestTestCrashInWasmWrongCrashTypeTest,
                        base.base_with_param_interface
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

pub unsafe fn gtest_traps_trap_handler_test_eval_generate_name_(
    ret: *mut string,
    info: *const TestParamInfo<TrapHandlerStyle>,
) {
    always_false();
    print_trap_handler_test_param(ret, *info);
}

pub unsafe fn gtest_traps_trap_handler_test_eval_generator_(ret: *mut ParamGenerator<TrapHandlerStyle>) {
    ValueArray::<FlatTuple<TrapHandlerStyle>>::to_trap_handler_style_param_generator(
        ret,
        &values::<TrapHandlerStyle>(TrapHandlerStyle::Default, TrapHandlerStyle::Callback),
    );
}

pub static GTEST_TRAPS_TRAP_HANDLER_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_traps_trap_handler_test_dummy() {
    *GTEST_TRAPS_TRAP_HANDLER_TEST_DUMMY.p() = {
        ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_trap_handler_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                &mut rt::scoped(string::with_s(c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(CodeLocation::new(
                    &mut rt::scoped(string::with_s(
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                    522,
                ))
                .0,
            ),
            &mut rt::scoped(string::with_s(c"Traps".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            Some(gtest_traps_trap_handler_test_eval_generator_),
            Some(gtest_traps_trap_handler_test_eval_generate_name_),
            c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
            522,
        )
    };
}
