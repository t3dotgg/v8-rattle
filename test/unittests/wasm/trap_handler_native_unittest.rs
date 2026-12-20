// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/trap-handler-native-unittest.cc

use crate::imports::sigemptyset;
use crate::include::v8_array_buffer::{ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable};
use crate::include::v8_initialization::V8;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_BackingStore_43bf7, unique_ptr_TestingAssemblerBuffer};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::sigaction::sigaction;
use crate::lib::x86_64_linux_gnu::bits::types::siginfo_t::siginfo_t;
use crate::lib::x86_64_linux_gnu::sys::ucontext::ucontext_t;
use crate::opaque::{CodeObjectRequiredTag, SharedFlagTag};
use crate::src::api::api::TryHandleWebAssemblyTrapPosix;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, builtin_call_jump_mode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::codegen::x64::assembler_x64::{Assembler, Immediate, Operand};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{Register, r10};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::simulator::internal_GeneratedCode_f6563;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::backing_store::{BackingStore, wasm_memory_flag};
use crate::src::trap_handler::handler_outside::{RegisterHandlerData, ReleaseHandlerData, SetLandingPad};
use crate::src::trap_handler::handler_outside_posix::RemoveTrapHandler;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::allocation::{GetRandomMmapAddr, jit_permission};
use crate::test_::common::assembler_tester::{AllocateAssemblerBuffer, TestingAssemblerBuffer};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::FlatTupleBase_ac4b;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::Values_TrapHandlerStyle_6bf4;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{AlwaysFalse, CodeLocation};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, internal_ValueArray_a8cdf,
};
use crate::third_party::googletest::src::googletest::src::gtest::GetBoolAssertionFailureMessage;
use rt::offset_of;

pub const scratch: Register = r10;

pub static g_test_handler_executed: rt::Global<bool> = rt::Global::new(false);

pub static g_old_segv_action: rt::Global<sigaction> = rt::Global::zeroed();

/// FPE or TRAP, depending on x64 or arm64.
pub static g_old_other_action: rt::Global<sigaction> = rt::Global::zeroed();

/// We get SIGBUS on Mac sometimes.
pub static g_old_bus_action: rt::Global<sigaction> = rt::Global::zeroed();

/// Flag to indicate if the test handler should call the trap handler as a first
/// chance handler.
pub static g_use_as_first_chance_handler: rt::Global<bool> = rt::Global::new(false);

pub type TrapHandlerStyle = i32;
/// The test uses the default trap handler of V8.
pub const kDefault: TrapHandlerStyle = 0;
/// The test installs the trap handler callback in its own test handler.
pub const kCallback: TrapHandlerStyle = 1;

pub unsafe fn PrintTrapHandlerTestParam(ret: *mut basic_string<i8>, info: TestParamInfo<i32>) {
    match info.param {
        kDefault => {
            <basic_string<i8>>::ctor_0(ret, c"DefaultTrapHandler".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        kCallback => {
            <basic_string<i8>>::ctor_0(ret, c"Callback".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest {
    pub base_TestWithPlatform: WithDefaultPlatformMixin<Test>,
    pub base_WithParamInterface_TrapHandlerStyle: WithParamInterface<i32>,
    /// The array buffer allocator and the isolate used in the tests.
    pub array_buffer_allocator_: *mut ArrayBuffer_Allocator,
    pub isolate_: *mut Isolate,
    /// The backing store used for testing the trap handler.
    pub backing_store_: __Cr_unique_ptr_BackingStore_43bf7,
    /// Address within the guard region of the wasm memory. Accessing this memory
    /// address causes a signal or exception.
    pub crash_address_: usize,
    /// Buffer for generated code.
    pub buffer_: unique_ptr_TestingAssemblerBuffer,
    /// Buffer for the code for the landing pad of the test handler.
    pub recovery_buffer_: unique_ptr_TestingAssemblerBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_vtable {
    pub destroy: unsafe fn(*mut TrapHandlerTest),
    pub delete: unsafe fn(*mut TrapHandlerTest),
    pub SetUp: unsafe fn(*mut TrapHandlerTest),
    pub TearDown: unsafe fn(*mut TrapHandlerTest),
    pub TestBody: unsafe fn(*mut TrapHandlerTest),
    pub Setup: unsafe fn(*mut TrapHandlerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TrapHandlerTest_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTest_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TrapHandlerTest_vtable {
            destroy: TrapHandlerTest::dtor,
            delete: |p0| unsafe {
                TrapHandlerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: TrapHandlerTest::SetUp,
            TearDown: TrapHandlerTest::TearDown,
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TrapHandlerTest, base_WithParamInterface_TrapHandlerStyle) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                TrapHandlerTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(TrapHandlerTest, base_WithParamInterface_TrapHandlerStyle))
                        as *mut TrapHandlerTest,
                )
            },
            delete: |p0| unsafe {
                TrapHandlerTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(TrapHandlerTest, base_WithParamInterface_TrapHandlerStyle))
                        as *mut TrapHandlerTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(TrapHandlerTest, base_WithParamInterface_TrapHandlerStyle))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TrapHandlerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base_WithParamInterface_TrapHandlerStyle = WithParamInterface::<i32>::testing_new_6c52f();
        (*this).base_TestWithPlatform.base.vptr = &raw const TrapHandlerTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_TrapHandlerStyle.vptr =
            &raw const TrapHandlerTest_VTABLE.0.1.slots as *const rt::Table;
        (*this).backing_store_ = __Cr_unique_ptr_BackingStore_43bf7::new_157();
        (*this).buffer_ = unique_ptr_TestingAssemblerBuffer::new_157();
        (*this).recovery_buffer_ = unique_ptr_TestingAssemblerBuffer::new_157();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_TestWithPlatform.base.vptr = &raw const TrapHandlerTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_TrapHandlerStyle.vptr =
            &raw const TrapHandlerTest_VTABLE.0.1.slots as *const rt::Table;
        unique_ptr_TestingAssemblerBuffer::__Cr_dtor_e1e7e(&raw mut (*this).recovery_buffer_);
        unique_ptr_TestingAssemblerBuffer::__Cr_dtor_e1e7e(&raw mut (*this).buffer_);
        __Cr_unique_ptr_BackingStore_43bf7::__Cr_dtor_e07b9(&raw mut (*this).backing_store_);
        WithParamInterface::<i32>::testing_dtor_fe9c4(&raw mut (*this).base_WithParamInterface_TrapHandlerStyle);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        Self::InstallFallbackHandler(this);
        // Set up the trap handler before allocating an isolate. Isolate allocation
        // registers the `WasmNull` unaccessible range with the trap handler *only*
        // if the trap handler is enabled at this point.
        Self::SetupTrapHandler(this, *WithParamInterface::<i32>::testing_GetParam_6e697());
        (*this).array_buffer_allocator_ = ArrayBuffer_Allocator::NewDefaultAllocator();
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = (*this).array_buffer_allocator_;
        (*this).isolate_ = Isolate::New(create_params);
        rt::check!(!(*this).isolate_.is_null(), V8_Fatal, c"(isolate_) != nullptr");
        __Cr_unique_ptr_BackingStore_43bf7::op_assign_unique_ptr_BackingStore_ref(
            &raw mut (*this).backing_store_,
            &mut rt::scoped(BackingStore::AllocateWasmMemory(
                Self::i_isolate(this),
                1,
                1,
                wasm_memory_flag::kWasmMemory32,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            ))
            .0,
        );
        rt::check!((*this).backing_store_.to_bool(), V8_Fatal, c"backing_store_");
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_HasGuardRegions_0(&mut BackingStore::has_guard_regions(
                    (*this).backing_store_.op_arrow(),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"backing_store_->has_guard_regions()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // The allocated backing store ends with a guard page.
        (*this).crash_address_ = (BackingStore::buffer_start((*this).backing_store_.op_arrow()) as usize)
            .wrapping_add(BackingStore::byte_length((*this).backing_store_.op_arrow(), memory_order_relaxed))
            .wrapping_add(32);
        // Allocate a buffer for the generated code.
        unique_ptr_TestingAssemblerBuffer::op_assign_unique_ptr_TestingAssemblerBuffer_ref(
            &raw mut (*this).buffer_,
            &mut rt::scoped(AllocateAssemblerBuffer(
                AssemblerBase::kDefaultBufferSize as usize,
                GetRandomMmapAddr(),
                jit_permission::kMapAsJittable,
            ))
            .0,
        );
    }

    #[inline]
    pub unsafe fn InstallFallbackHandler(this: *mut Self) {
        // Set up a signal handler to recover from the expected crash.
        rt::local!(action, sigaction);
        *(*action).__sigaction_handler.sa_sigaction() =
            rt::c_callback(Some(Self::SignalHandler as unsafe fn(i32, *mut siginfo_t, *mut rt::c_void)));
        sigemptyset(&raw mut (*action).sa_mask);
        (*action).sa_flags = 4 | 0x08000000;
        // SIGSEGV happens for wasm oob memory accesses on Linux.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"sigaction(11, &action, &g_old_segv_action)".as_ptr(),
                &0,
                &rt::sigaction(11i32, action as *const rt::c_void, g_old_segv_action.p() as *mut rt::c_void),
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
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // SIGBUS happens for wasm oob memory accesses on macOS.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"sigaction(7, &action, &g_old_bus_action)".as_ptr(),
                &0,
                &rt::sigaction(7i32, action as *const rt::c_void, g_old_bus_action.p() as *mut rt::c_void),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // SIGFPE to simulate crashes which are not handled by the trap handler.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"sigaction(8, &action, &g_old_other_action)".as_ptr(),
                &0,
                &rt::sigaction(8i32, action as *const rt::c_void, g_old_other_action.p() as *mut rt::c_void),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        unique_ptr_TestingAssemblerBuffer::reset_TestingAssemblerBuffer_ptr(
            &raw mut (*this).buffer_,
            std::ptr::null_mut::<TestingAssemblerBuffer>(),
        );
        unique_ptr_TestingAssemblerBuffer::reset_TestingAssemblerBuffer_ptr(
            &raw mut (*this).recovery_buffer_,
            std::ptr::null_mut::<TestingAssemblerBuffer>(),
        );
        __Cr_unique_ptr_BackingStore_43bf7::__Cr_reset_BackingStore_ptr_57b89(
            &raw mut (*this).backing_store_,
            std::ptr::null_mut::<BackingStore>(),
        );
        Isolate::Dispose((*this).isolate_);
        if !(*this).array_buffer_allocator_.is_null() {
            ((**((*this).array_buffer_allocator_ as *const *const ArrayBuffer_Allocator_vtable)).delete)(
                (*this).array_buffer_allocator_,
            );
        }
        // Clean up the trap handler
        RemoveTrapHandler();
        if !*g_test_handler_executed.p() {
            // The test handler cleans up the signal handler setup in the test. If the
            // test handler was not called, we have to do the cleanup ourselves.
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"sigaction(11, &g_old_segv_action, nullptr)".as_ptr(),
                    &0,
                    &rt::sigaction(
                        11i32,
                        g_old_segv_action.p() as *const rt::c_void,
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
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
                            c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            158,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"sigaction(7, &g_old_bus_action, nullptr)".as_ptr(),
                    &0,
                    &rt::sigaction(7i32, g_old_bus_action.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>()),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            159,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"0".as_ptr(),
                    c"sigaction(8, &g_old_other_action, nullptr)".as_ptr(),
                    &0,
                    &rt::sigaction(
                        8i32,
                        g_old_other_action.p() as *const rt::c_void,
                        std::ptr::null_mut::<rt::c_void>(),
                    ),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            161,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn RecoveryHandler() {}

    #[inline]
    pub unsafe fn SignalHandler(signal: i32, info: *mut siginfo_t, context: *mut rt::c_void) {
        if *g_use_as_first_chance_handler.p() {
            if TryHandleWebAssemblyTrapPosix(signal, info, context) {
                return;
            }
        }
        // Reset the signal handler, to avoid that this signal handler is called
        // repeatedly.
        rt::sigaction(11i32, g_old_segv_action.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
        rt::sigaction(8i32, g_old_other_action.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
        rt::sigaction(7i32, g_old_bus_action.p() as *const rt::c_void, std::ptr::null_mut::<rt::c_void>());
        *g_test_handler_executed.p() = true;
        // Set the $rip to the recovery code.
        let uc = context as *mut ucontext_t;
        let recovery_handler: usize = rt::fn_address(Self::RecoveryHandler as unsafe fn());
        (*uc).uc_mcontext.gregs[16] = recovery_handler as i64;
    }

    #[inline]
    pub unsafe fn SetupTrapHandler(this: *mut Self, style: TrapHandlerStyle) {
        let use_default_handler = style == kDefault;
        *g_use_as_first_chance_handler.p() = !use_default_handler;
        rt::check!(
            V8::EnableWebAssemblyTrapHandler(use_default_handler),
            V8_Fatal,
            c"v8::V8::EnableWebAssemblyTrapHandler(use_default_handler)"
        );
    }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).isolate_ as *mut crate::src::execution::isolate::Isolate
    }

    /// Execute the code in buffer.
    #[inline]
    pub unsafe fn ExecuteBuffer(this: *mut Self) {
        TestingAssemblerBuffer::MakeExecutable((*this).buffer_.op_arrow());
        internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_Call_b2755(
            &mut internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_FromAddress_Isolate_ptr_usize_d2185(
                Self::i_isolate(this),
                {
                    let this_1 = (*this).buffer_.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_1)
                } as usize,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*g_test_handler_executed.p()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        265,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_test_handler_executed".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }

    /// Execute the code in buffer. We expect a crash which we recover from in the
    /// test handler.
    #[inline]
    pub unsafe fn ExecuteExpectCrash(this: *mut Self, buffer: *mut TestingAssemblerBuffer, check_wasm_flag: bool) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*g_test_handler_executed.p()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_test_handler_executed".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        TestingAssemblerBuffer::MakeExecutable(buffer);
        internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_Call_b2755(
            &mut internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_FromAddress_Isolate_ptr_usize_d2185(
                Self::i_isolate(this),
                TestingAssemblerBuffer::start(buffer) as usize,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(*g_test_handler_executed.p()),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                            __size_: 57,
                            _of: std::marker::PhantomData,
                        },
                        277,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"g_test_handler_executed".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        *g_test_handler_executed.p() = false;
    }
}

// TODO(almuthanna): These tests were skipped because they cause a crash when
// they are ran on Fuchsia. This issue should be solved later on
// Ticket: https://crbug.com/1028617

pub static landing_pad: rt::Global<Option<unsafe fn()>> = rt::Global::new(None);

pub unsafe fn LandingPadTrampoline() { rt::known(*landing_pad.p())(); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_TestTrapHandlerRecovery_Test {
    pub base: TrapHandlerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_TestTrapHandlerRecovery_Test_vtable {
    pub destroy: unsafe fn(*mut TrapHandlerTest_TestTrapHandlerRecovery_Test),
    pub delete: unsafe fn(*mut TrapHandlerTest_TestTrapHandlerRecovery_Test),
    pub SetUp: unsafe fn(*mut TrapHandlerTest_TestTrapHandlerRecovery_Test),
    pub TearDown: unsafe fn(*mut TrapHandlerTest_TestTrapHandlerRecovery_Test),
    pub TestBody: unsafe fn(*mut TrapHandlerTest_TestTrapHandlerRecovery_Test),
    pub Setup: unsafe fn(*mut TrapHandlerTest_TestTrapHandlerRecovery_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TrapHandlerTest_TestTrapHandlerRecovery_Test_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTest_TestTrapHandlerRecovery_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TrapHandlerTest_TestTrapHandlerRecovery_Test_vtable {
            destroy: TrapHandlerTest_TestTrapHandlerRecovery_Test::dtor,
            delete: |p0| unsafe {
                TrapHandlerTest_TestTrapHandlerRecovery_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { TrapHandlerTest::SetUp(p0 as *mut TrapHandlerTest) },
            TearDown: |p0| unsafe { TrapHandlerTest::TearDown(p0 as *mut TrapHandlerTest) },
            TestBody: TrapHandlerTest_TestTrapHandlerRecovery_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TrapHandlerTest_TestTrapHandlerRecovery_Test,
            base.base_WithParamInterface_TrapHandlerStyle
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                TrapHandlerTest_TestTrapHandlerRecovery_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestTrapHandlerRecovery_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                ))
                    as *mut TrapHandlerTest_TestTrapHandlerRecovery_Test)
            },
            delete: |p0| unsafe {
                TrapHandlerTest_TestTrapHandlerRecovery_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestTrapHandlerRecovery_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                ))
                    as *mut TrapHandlerTest_TestTrapHandlerRecovery_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestTrapHandlerRecovery_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TrapHandlerTest_TestTrapHandlerRecovery_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::AddTestPattern_TestMetaFactoryBase_TrapHandlerStyle_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_TrapHandlerTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 312);
                t_2.live()
            }), c"TrapHandlerTest".as_ptr(), c"TestTrapHandlerRecovery".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>()) as *mut TestMetaFactory<Self, TrapHandlerStyle>, TestMetaFactory::<Self, TrapHandlerStyle>::internal_new_8e834()) as *mut TestMetaFactoryBase<i32>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 312);
                t_5.live()
            });
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that the wasm trap handler can recover a memory access violation in
        // wasm code (we fake the wasm code and the access violation).
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor_AssemblerOptions_ref(
            masm,
            TrapHandlerTest::i_isolate(this as *const TrapHandlerTest),
            &AssemblerOptions {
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
            TestingAssemblerBuffer::CreateView((*this).base.buffer_.op_arrow()),
        );
        let _masm = rt::guard(masm);
        MacroAssembler::Move_Register_usize_Mode(masm, scratch, (*this).base.crash_address_, RelocInfo::NO_INFO);
        let crash_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        Assembler::testl_Operand_Immediate(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, scratch, 0);
                *v_1
            },
            Immediate::new(1),
        );
        let recovery_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        MacroAssembler::Ret(masm);
        let mut desc = CodeDesc::new();
        Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr(
            masm as *mut Assembler,
            std::ptr::null_mut::<LocalIsolate>(),
            &raw mut desc,
        );
        let protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        RegisterHandlerData(desc.buffer as usize, desc.instr_size as usize, 1, &raw const protected_instruction);
        let this_2 = (*this).base.buffer_.op_arrow() as *const TestingAssemblerBuffer;
        *landing_pad.p() =
            rt::fn_from_address(TestingAssemblerBuffer::start(this_2).offset(recovery_offset as isize) as usize);
        SetLandingPad(rt::fn_address(LandingPadTrampoline as unsafe fn()));
        TrapHandlerTest::ExecuteBuffer(this as *mut TrapHandlerTest);
        SetLandingPad(0);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TrapHandlerTest::ctor(this as *mut TrapHandlerTest);
        *(this as *mut *const rt::Table) =
            &raw const TrapHandlerTest_TestTrapHandlerRecovery_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_TrapHandlerStyle.vptr =
            &raw const TrapHandlerTest_TestTrapHandlerRecovery_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static TrapHandlerTest_TestTrapHandlerRecovery_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_TrapHandlerTest_TestTrapHandlerRecovery_Test_gtest_registering_dummy_() {
    *TrapHandlerTest_TestTrapHandlerRecovery_Test_gtest_registering_dummy_.p() =
        TrapHandlerTest_TestTrapHandlerRecovery_Test::AddToRegistry();
}

impl TrapHandlerTest_TestTrapHandlerRecovery_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TrapHandlerTest::dtor(this as *mut TrapHandlerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_TestReleaseHandlerData_Test {
    pub base: TrapHandlerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_TestReleaseHandlerData_Test_vtable {
    pub destroy: unsafe fn(*mut TrapHandlerTest_TestReleaseHandlerData_Test),
    pub delete: unsafe fn(*mut TrapHandlerTest_TestReleaseHandlerData_Test),
    pub SetUp: unsafe fn(*mut TrapHandlerTest_TestReleaseHandlerData_Test),
    pub TearDown: unsafe fn(*mut TrapHandlerTest_TestReleaseHandlerData_Test),
    pub TestBody: unsafe fn(*mut TrapHandlerTest_TestReleaseHandlerData_Test),
    pub Setup: unsafe fn(*mut TrapHandlerTest_TestReleaseHandlerData_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TrapHandlerTest_TestReleaseHandlerData_Test_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTest_TestReleaseHandlerData_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TrapHandlerTest_TestReleaseHandlerData_Test_vtable {
            destroy: TrapHandlerTest_TestReleaseHandlerData_Test::dtor,
            delete: |p0| unsafe {
                TrapHandlerTest_TestReleaseHandlerData_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { TrapHandlerTest::SetUp(p0 as *mut TrapHandlerTest) },
            TearDown: |p0| unsafe { TrapHandlerTest::TearDown(p0 as *mut TrapHandlerTest) },
            TestBody: TrapHandlerTest_TestReleaseHandlerData_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TrapHandlerTest_TestReleaseHandlerData_Test,
            base.base_WithParamInterface_TrapHandlerStyle
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                TrapHandlerTest_TestReleaseHandlerData_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestReleaseHandlerData_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                ))
                    as *mut TrapHandlerTest_TestReleaseHandlerData_Test)
            },
            delete: |p0| unsafe {
                TrapHandlerTest_TestReleaseHandlerData_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestReleaseHandlerData_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                ))
                    as *mut TrapHandlerTest_TestReleaseHandlerData_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestReleaseHandlerData_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TrapHandlerTest_TestReleaseHandlerData_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::AddTestPattern_TestMetaFactoryBase_TrapHandlerStyle_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_TrapHandlerTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 362);
                t_2.live()
            }), c"TrapHandlerTest".as_ptr(), c"TestReleaseHandlerData".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>()) as *mut TestMetaFactory<Self, TrapHandlerStyle>, TestMetaFactory::<Self, TrapHandlerStyle>::internal_new_4744d()) as *mut TestMetaFactoryBase<i32>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 362);
                t_5.live()
            });
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that after we release handler data in the trap handler, it cannot
        // recover from the specific memory access violation anymore.
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor_AssemblerOptions_ref(
            masm,
            TrapHandlerTest::i_isolate(this as *const TrapHandlerTest),
            &AssemblerOptions {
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
            TestingAssemblerBuffer::CreateView((*this).base.buffer_.op_arrow()),
        );
        let _masm = rt::guard(masm);
        MacroAssembler::Move_Register_usize_Mode(masm, scratch, (*this).base.crash_address_, RelocInfo::NO_INFO);
        let crash_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        Assembler::testl_Operand_Immediate(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, scratch, 0);
                *v_1
            },
            Immediate::new(1),
        );
        let recovery_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        MacroAssembler::Ret(masm);
        let mut desc = CodeDesc::new();
        Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr(
            masm as *mut Assembler,
            std::ptr::null_mut::<LocalIsolate>(),
            &raw mut desc,
        );
        let protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        let handler_id =
            RegisterHandlerData(desc.buffer as usize, desc.instr_size as usize, 1, &raw const protected_instruction);
        let this_2 = (*this).base.buffer_.op_arrow() as *const TestingAssemblerBuffer;
        *landing_pad.p() =
            rt::fn_from_address(TestingAssemblerBuffer::start(this_2).offset(recovery_offset as isize) as usize);
        SetLandingPad(rt::fn_address(LandingPadTrampoline as unsafe fn()));
        TrapHandlerTest::ExecuteBuffer(this as *mut TrapHandlerTest);
        // Deregister from the trap handler. The trap handler should not do the
        // recovery now.
        ReleaseHandlerData(handler_id);
        TrapHandlerTest::ExecuteExpectCrash(this as *mut TrapHandlerTest, (*this).base.buffer_.get(), true);
        SetLandingPad(0);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TrapHandlerTest::ctor(this as *mut TrapHandlerTest);
        *(this as *mut *const rt::Table) =
            &raw const TrapHandlerTest_TestReleaseHandlerData_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_TrapHandlerStyle.vptr =
            &raw const TrapHandlerTest_TestReleaseHandlerData_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static TrapHandlerTest_TestReleaseHandlerData_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_TrapHandlerTest_TestReleaseHandlerData_Test_gtest_registering_dummy_() {
    *TrapHandlerTest_TestReleaseHandlerData_Test_gtest_registering_dummy_.p() =
        TrapHandlerTest_TestReleaseHandlerData_Test::AddToRegistry();
}

impl TrapHandlerTest_TestReleaseHandlerData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TrapHandlerTest::dtor(this as *mut TrapHandlerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test {
    pub base: TrapHandlerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_vtable {
    pub destroy: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test),
    pub delete: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test),
    pub SetUp: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test),
    pub TearDown: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test),
    pub TestBody: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test),
    pub Setup: unsafe fn(
        *mut TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_vtable {
            destroy: TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test::dtor,
            delete: |p0| unsafe {
                TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { TrapHandlerTest::SetUp(p0 as *mut TrapHandlerTest) },
            TearDown: |p0| unsafe { TrapHandlerTest::TearDown(p0 as *mut TrapHandlerTest) },
            TestBody: TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test,
            base.base_WithParamInterface_TrapHandlerStyle
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                ))
                    as *mut TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test)
            },
            delete: |p0| unsafe {
                TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                ))
                    as *mut TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::AddTestPattern_TestMetaFactoryBase_TrapHandlerStyle_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_TrapHandlerTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 418);
                t_2.live()
            }), c"TrapHandlerTest".as_ptr(), c"TestCrashInWasmNoProtectedInstruction".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>()) as *mut TestMetaFactory<Self, TrapHandlerStyle>, TestMetaFactory::<Self, TrapHandlerStyle>::internal_new_9131c()) as *mut TestMetaFactoryBase<i32>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 418);
                t_5.live()
            });
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that if the crash in wasm happened at an instruction which is not
        // protected, then the trap handler does not handle it.
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor_AssemblerOptions_ref(
            masm,
            TrapHandlerTest::i_isolate(this as *const TrapHandlerTest),
            &AssemblerOptions {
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
            TestingAssemblerBuffer::CreateView((*this).base.buffer_.op_arrow()),
        );
        let _masm = rt::guard(masm);
        let no_crash_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        MacroAssembler::Move_Register_usize_Mode(masm, scratch, (*this).base.crash_address_, RelocInfo::NO_INFO);
        Assembler::testl_Operand_Immediate(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, scratch, 0);
                *v_1
            },
            Immediate::new(1),
        );
        MacroAssembler::Ret(masm);
        let mut desc = CodeDesc::new();
        Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr(
            masm as *mut Assembler,
            std::ptr::null_mut::<LocalIsolate>(),
            &raw mut desc,
        );
        let protected_instruction = TrappingInstructionData { instr_offset: no_crash_offset };
        RegisterHandlerData(desc.buffer as usize, desc.instr_size as usize, 1, &raw const protected_instruction);
        TrapHandlerTest::ExecuteExpectCrash(this as *mut TrapHandlerTest, (*this).base.buffer_.get(), true);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TrapHandlerTest::ctor(this as *mut TrapHandlerTest);
        *(this as *mut *const rt::Table) =
            &raw const TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_TrapHandlerStyle.vptr =
            &raw const TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_gtest_registering_dummy_() {
    *TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test_gtest_registering_dummy_.p() =
        TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test::AddToRegistry();
}

impl TrapHandlerTest_TestCrashInWasmNoProtectedInstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TrapHandlerTest::dtor(this as *mut TrapHandlerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_TestCrashInWasmWrongCrashType_Test {
    pub base: TrapHandlerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_vtable {
    pub destroy: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmWrongCrashType_Test),
    pub delete: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmWrongCrashType_Test),
    pub SetUp: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmWrongCrashType_Test),
    pub TearDown: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmWrongCrashType_Test),
    pub TestBody: unsafe fn(*mut TrapHandlerTest_TestCrashInWasmWrongCrashType_Test),
    pub Setup:
        unsafe fn(*mut TrapHandlerTest_TestCrashInWasmWrongCrashType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_VTABLE: rt::Const<(
    rt::VTable<TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_vtable {
            destroy: TrapHandlerTest_TestCrashInWasmWrongCrashType_Test::dtor,
            delete: |p0| unsafe {
                TrapHandlerTest_TestCrashInWasmWrongCrashType_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { TrapHandlerTest::SetUp(p0 as *mut TrapHandlerTest) },
            TearDown: |p0| unsafe { TrapHandlerTest::TearDown(p0 as *mut TrapHandlerTest) },
            TestBody: TrapHandlerTest_TestCrashInWasmWrongCrashType_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TrapHandlerTest_TestCrashInWasmWrongCrashType_Test,
            base.base_WithParamInterface_TrapHandlerStyle
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<i32> {
            destroy: |p0| unsafe {
                TrapHandlerTest_TestCrashInWasmWrongCrashType_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestCrashInWasmWrongCrashType_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                ))
                    as *mut TrapHandlerTest_TestCrashInWasmWrongCrashType_Test)
            },
            delete: |p0| unsafe {
                TrapHandlerTest_TestCrashInWasmWrongCrashType_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestCrashInWasmWrongCrashType_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                ))
                    as *mut TrapHandlerTest_TestCrashInWasmWrongCrashType_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TrapHandlerTest_TestCrashInWasmWrongCrashType_Test,
                    base.base_WithParamInterface_TrapHandlerStyle
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TrapHandlerTest_TestCrashInWasmWrongCrashType_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::AddTestPattern_TestMetaFactoryBase_TrapHandlerStyle_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_TrapHandlerTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 459);
                t_2.live()
            }), c"TrapHandlerTest".as_ptr(), c"TestCrashInWasmWrongCrashType".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, TrapHandlerStyle>>()) as *mut TestMetaFactory<Self, TrapHandlerStyle>, TestMetaFactory::<Self, TrapHandlerStyle>::internal_new_e99bb()) as *mut TestMetaFactoryBase<i32>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 459);
                t_5.live()
            });
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test that if the crash reason is not a memory access violation, then the
        // wasm trap handler does not handle it.
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor_AssemblerOptions_ref(
            masm,
            TrapHandlerTest::i_isolate(this as *const TrapHandlerTest),
            &AssemblerOptions {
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
            TestingAssemblerBuffer::CreateView((*this).base.buffer_.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::xorq_Register_Register(masm as *mut Assembler, scratch, scratch);
        let crash_offset = AssemblerBase::pc_offset(masm as *const AssemblerBase) as u32;
        Assembler::divq_Register(masm as *mut Assembler, scratch);
        MacroAssembler::Ret(masm);
        let mut desc = CodeDesc::new();
        Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr(
            masm as *mut Assembler,
            std::ptr::null_mut::<LocalIsolate>(),
            &raw mut desc,
        );
        let protected_instruction = TrappingInstructionData { instr_offset: crash_offset };
        RegisterHandlerData(desc.buffer as usize, desc.instr_size as usize, 1, &raw const protected_instruction);
        // On Posix, the V8 default trap handler does not register for SIGFPE,
        // therefore the thread-in-wasm flag is never reset in this test. We
        // therefore do not check the value of this flag.
        let check_wasm_flag = *WithParamInterface::<i32>::testing_GetParam_6e697() != kDefault;
        TrapHandlerTest::ExecuteExpectCrash(this as *mut TrapHandlerTest, (*this).base.buffer_.get(), check_wasm_flag);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TrapHandlerTest::ctor(this as *mut TrapHandlerTest);
        *(this as *mut *const rt::Table) =
            &raw const TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_TrapHandlerStyle.vptr =
            &raw const TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_gtest_registering_dummy_() {
    *TrapHandlerTest_TestCrashInWasmWrongCrashType_Test_gtest_registering_dummy_.p() =
        TrapHandlerTest_TestCrashInWasmWrongCrashType_Test::AddToRegistry();
}

impl TrapHandlerTest_TestCrashInWasmWrongCrashType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TrapHandlerTest::dtor(this as *mut TrapHandlerTest); }
}

pub unsafe fn gtest_TrapsTrapHandlerTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<i32>,
) {
    AlwaysFalse();
    PrintTrapHandlerTestParam(ret, *info);
}

pub unsafe fn gtest_TrapsTrapHandlerTest_EvalGenerator_(ret: *mut ParamGenerator<i32>) {
    internal_ValueArray_a8cdf::<TrapHandlerStyle, FlatTupleBase_ac4b>::to_ParamGenerator_TrapHandlerStyle_TrapHandlerStyle(ret, &Values_TrapHandlerStyle_6bf4(kDefault, kCallback));
}

pub static gtest_TrapsTrapHandlerTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_TrapsTrapHandlerTest_dummy_() {
    *gtest_TrapsTrapHandlerTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<TrapHandlerTest, TrapHandlerStyle>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_TrapHandlerTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"TrapHandlerTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        522,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::ctor_0(t_4.p(), c"Traps".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_TrapsTrapHandlerTest_EvalGenerator_),
            Some(gtest_TrapsTrapHandlerTest_EvalGenerateName_),
            c"../../test/unittests/wasm/trap-handler-native-unittest.cc".as_ptr(),
            522,
        )
    };
}
