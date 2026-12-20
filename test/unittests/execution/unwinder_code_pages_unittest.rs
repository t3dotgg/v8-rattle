// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/execution/unwinder-code-pages-unittest.cc

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_isolate;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_unwinder::{JSEntryStubs, MemoryRange, RegisterState, Unwinder};
use crate::include::v8_value::Value;
use crate::lib::algorithm::find_if_ptr;
use crate::lib::memory::{
    UniquePtrU8ArrayU8, UniquePtrUnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest,
    UniquePtrUnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_gt, check_le, check_null, cmp_eq_impl_ptr_3, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::AllocationSpace;
use crate::src::copies::base::logging::cmp_lt_impl_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::CodeBuilder;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::api::api_test_utils::{LocalContext, compile_run_str, v8_str};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

macro_rules! check_eq_value_register {
    ($uiuntptr_value:expr, $register_value:expr, $text:literal) => {
        let _cmp = crate::src::base::logging::cmp_eq_impl_void($uiuntptr_value as *mut rt::c_void, $register_value);
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_eq_value_register;

/// How much the js_entry frame occupies in the stack.
pub const JS_ENTRY_FRAME_SPACE: i32 = 3;

/// Builds the stack from {stack} as x64 expects it.
/// TODO(solanes): Build the js_entry stack in the way the builtin builds it.
pub unsafe fn build_js_entry_stack(stack: *mut usize) {
    *stack.add(0) = stack.add(0) as usize; // saved FP.
    *stack.add(1) = 100; // Return address into C++ code.
    *stack.add(2) = stack.add(2) as usize; // saved SP.
}

pub static FAKE_STACK_BASE: rt::Global<*const rt::c_void> = rt::Global::new(std::ptr::null::<rt::c_void>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        let entry_stubs = JSEntryStubs::new(); // Fields are initialized to nullptr.
        rt::object!(register_state = RegisterState::construct());
        let pages_length: usize = 0;
        let code_pages: *mut MemoryRange = std::ptr::null_mut::<MemoryRange>();
        let unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            code_pages,
            register_state,
            *FAKE_STACK_BASE.p(),
        );
        check!(!unwound, c"!unwound");
        // The register state should not change when unwinding fails.
        check_null!((*register_state).fp, c"(register_state.fp) == nullptr");
        check_null!((*register_state).sp, c"(register_state.sp) == nullptr");
        check_null!((*register_state).pc, c"(register_state.pc) == nullptr");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_BadState_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                131,
            ),
            UniquePtrUnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest>::new_unwinder_code_pages_test_unwind_bad_state_fail_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_BAD_STATE_FAIL_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest),
    pub setup:
        unsafe fn(*mut UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_BAD_STATE_FAIL_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Unwind a middle JS frame (i.e not the js_entry one).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let i_isolate = isolate as *mut Isolate;
        let entry_stubs = v8_isolate::Isolate::get_js_entry_stubs(isolate);
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages as *mut MemoryRange, rt::len(code_pages), |e_1| *e_1 = MemoryRange::new());
        let pages_length =
            v8_isolate::Isolate::copy_code_pages(isolate, rt::len(code_pages), code_pages as *mut MemoryRange);
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::object!(register_state = RegisterState::construct());
        // {stack} here mocks the stack, where the top of the stack (i.e the lowest
        // addresses) are represented by lower indices.
        let mut stack = rt::room!([usize; 3]);
        let stack_base = (&raw mut stack as *mut usize).add(arraysize!(stack)) as *mut rt::c_void;
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        stack[0] = (&raw mut stack as *mut usize).add(2) as usize; // saved FP.
        stack[1] = 202; // Return address into C++ code.
        stack[2] = (&raw mut stack as *mut usize).add(2) as usize; // saved SP.
        (*register_state).sp = &raw mut stack as *mut rt::c_void;
        (*register_state).fp = &raw mut stack as *mut rt::c_void;
        // Put the current PC inside of a valid builtin.
        let builtin = Builtins::code_handle(Isolate::builtins(i_isolate), builtin::StringEqual).deref();
        let offset: usize = 40;
        let _cmp = cmp_lt_impl_usize(offset, Code::instruction_size(builtin.arrow()));
        rt::check!(_cmp, v8_fatal, c"offset < builtin->instruction_size()");
        (*register_state).pc = Code::instruction_start(builtin.arrow()).wrapping_add(offset) as *mut rt::c_void;
        let unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            code_pages as *const MemoryRange,
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
        check_eq_value_register!(
            stack[0],
            (*register_state).fp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp"
        );
        check_eq_value_register!(
            stack[1],
            (*register_state).pc,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc"
        );
        check_eq_value_register!(
            stack[2],
            (*register_state).sp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_builtin_pc_in_middle_success_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_BuiltinPCInMiddle_Success_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrUnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest>::new_unwinder_code_pages_test_unwind_builtin_pc_in_middle_success_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Unwind a middle JS frame (i.e not the js_entry one).
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// The unwinder should be able to unwind even if we haven't properly set up the
/// current frame, as long as there is another JS frame underneath us (i.e. as
/// long as the PC isn't in js_entry). This test puts the PC at the start
/// of a JS builtin and creates a fake js_entry frame before it on the stack. The
/// unwinder should be able to unwind to the C++ frame before the js_entry frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let i_isolate = isolate as *mut Isolate;
        let entry_stubs = v8_isolate::Isolate::get_js_entry_stubs(isolate);
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages as *mut MemoryRange, rt::len(code_pages), |e_1| *e_1 = MemoryRange::new());
        rt::object!(register_state = RegisterState::construct());
        let code_length: usize = 40;
        let mut code: [usize; 40] = [0; 40];
        // We use add_code_range so that |code| is inserted in order.
        Isolate::add_code_range(i_isolate, &raw mut code as *mut usize as usize, code_length * size_of::<usize>());
        let pages_length =
            v8_isolate::Isolate::copy_code_pages(isolate, rt::len(code_pages), code_pages as *mut MemoryRange);
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::local!(stack, [usize; 6]);
        let stack_base = (stack as *mut usize).add(rt::len(stack)) as *mut rt::c_void;
        (*stack)[0] = 101;
        // Return address into JS code. It doesn't matter that this is not actually in
        // js_entry, because we only check that for the top frame.
        (*stack)[1] = (&raw mut code as *mut usize).add(10) as usize;
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        (*stack)[2] = (stack as *mut usize).add(5) as usize; // saved FP.
        (*stack)[3] = 303; // Return address into C++ code.
        (*stack)[4] = (stack as *mut usize).add(4) as usize;
        (*stack)[5] = 505;
        (*register_state).sp = stack as *mut rt::c_void;
        (*register_state).fp = (stack as *mut usize).add(2) as *mut rt::c_void; // FP to the js_entry frame.
        // Put the current PC at the start of a valid builtin, so that we are setting
        // up the frame.
        let builtin = Builtins::code_handle(Isolate::builtins(i_isolate), builtin::StringEqual).deref();
        (*register_state).pc = Code::instruction_start(builtin.arrow()) as *mut rt::c_void;
        let unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            code_pages as *const MemoryRange,
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
        check_eq_value_register!(
            (*stack)[2],
            (*register_state).fp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp"
        );
        check_eq_value_register!(
            (*stack)[3],
            (*register_state).pc,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc"
        );
        check_eq_value_register!(
            (*stack)[4],
            (*register_state).sp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_AT_START_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_builtin_pc_at_start_success_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_AT_START_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_BuiltinPCAtStart_Success_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                193,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                193,
            ),
            UniquePtrUnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest>::new_unwinder_code_pages_test_unwind_builtin_pc_at_start_success_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_AT_START_SUCCESS_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // The unwinder should be able to unwind even if we haven't properly set up the
        // current frame, as long as there is another JS frame underneath us (i.e. as
        // long as the PC isn't in js_entry). This test puts the PC at the start
        // of a JS builtin and creates a fake js_entry frame before it on the stack. The
        // unwinder should be able to unwind to the C++ frame before the js_entry frame.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_AT_START_SUCCESS_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static FOO_SOURCE: rt::Global<*const i8> = rt::Global::new(c"\n  function foo(a, b) {\n    let x = a * b;\n    let y = x ^ b;\n    let z = y / a;\n    return x + y - z;\n  };\n  %PrepareFunctionForOptimization(foo);\n  foo(1, 2);\n  foo(1, 2);\n  %OptimizeFunctionOnNextCall(foo);\n  foo(1, 2);\n".as_ptr());

pub unsafe fn pages_contains_address(length: usize, pages: *mut MemoryRange, search_address: usize) -> bool {
    let addr = search_address as *mut u8;
    let it = find_if_ptr::<MemoryRange, PagesContainsAddressClosure>(
        pages,
        pages.add(length),
        PagesContainsAddressClosure { addr },
    );
    it != pages.add(length)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagesContainsAddressClosure {
    pub addr: *mut u8,
}

impl PagesContainsAddressClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        let page_start = r.start as *const u8;
        let page_end = page_start.add(r.length_in_bytes);
        (*this).addr as *const u8 >= page_start && ((*this).addr as *const u8) < page_end
    }
}

impl Call<MemoryRange, bool, 0, (), 0> for PagesContainsAddressClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, r: MemoryRange) -> bool { PagesContainsAddressClosure::call(this, r) }
}

/// Check that we can unwind when the pc is within an optimized code object on
/// the V8 heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let i_isolate = isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let entry_stubs = v8_isolate::Isolate::get_js_entry_stubs(isolate);
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages as *mut MemoryRange, rt::len(code_pages), |e_1| *e_1 = MemoryRange::new());
        rt::object!(register_state = RegisterState::construct());
        let mut stack = rt::room!([usize; 3]);
        let stack_base = (&raw mut stack as *mut usize).add(arraysize!(stack)) as *mut rt::c_void;
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        stack[0] = (&raw mut stack as *mut usize).add(2) as usize; // saved FP.
        stack[1] = 202; // Return address into C++ code.
        stack[2] = (&raw mut stack as *mut usize).add(2) as usize; // saved SP.
        (*register_state).sp = &raw mut stack as *mut rt::c_void;
        (*register_state).fp = &raw mut stack as *mut rt::c_void;
        // Create an on-heap code object. Make sure we run the function so that it is
        // compiled and not just marked for lazy compilation.
        compile_run_str(*FOO_SOURCE.p());
        let local_foo = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&LocalContext::local(env)))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
        )));
        let foo = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_direct_handle_function(Local::<Function>::deref(&raw const local_foo)),
        );
        // Put the current PC inside of the created code object.
        let code = JSFunction::code(foo.arrow().arrow().arrow(), IsolateForSandbox::new::<Isolate>(i_isolate));
        // We don't produce optimized code when run with --no-turbofan and
        // --no-maglev.
        if !Code::is_optimized_code(code.arrow()) {
            return;
        }
        // We don't want the offset too early or it could be the `push rbp`
        // instruction (which is not at the start of generated code, because the lazy
        // deopt check happens before frame setup).
        let offset = Code::instruction_size(code.arrow()).wrapping_sub(20) as usize;
        let _cmp = cmp_lt_impl_usize(offset, Code::instruction_size(code.arrow()));
        rt::check!(_cmp, v8_fatal, c"offset < code->instruction_size()");
        let pc = Code::instruction_start(code.arrow()).wrapping_add(offset);
        (*register_state).pc = pc as *mut rt::c_void;
        // Get code pages from the API now that the code obejct exists and check that
        // our code objects is on one of the pages.
        let pages_length =
            v8_isolate::Isolate::copy_code_pages(isolate, rt::len(code_pages), code_pages as *mut MemoryRange);
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        check!(
            pages_contains_address(pages_length, code_pages as *mut MemoryRange, pc),
            c"PagesContainsAddress(pages_length, code_pages, pc)"
        );
        let unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            code_pages as *const MemoryRange,
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
        check_eq_value_register!(
            stack[0],
            (*register_state).fp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp"
        );
        check_eq_value_register!(
            stack[1],
            (*register_state).pc,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc"
        );
        check_eq_value_register!(
            stack[2],
            (*register_state).sp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_CODE_OBJECT_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_code_object_pc_in_middle_success_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_CODE_OBJECT_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                271,
            ),
            UniquePtrUnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest>::new_unwinder_code_pages_test_unwind_code_object_pc_in_middle_success_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_CODE_OBJECT_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Check that we can unwind when the pc is within an optimized code object on
        // the V8 heap.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_CODE_OBJECT_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// If the PC is within js_entry but we haven't set up the frame yet, then we
/// cannot unwind.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let mut entry_stubs = v8_isolate::Isolate::get_js_entry_stubs(isolate);
        let mut code_pages = rt::room!([MemoryRange; 1]);
        rt::construct_array(&raw mut code_pages as *mut MemoryRange, rt::len(&raw const code_pages), |e_1| {
            *e_1 = MemoryRange::new()
        });
        let pages_length: usize = 1;
        rt::object!(register_state = RegisterState::construct());
        let code_length: usize = 40;
        let mut code: [usize; 40] = [0; 40];
        code_pages[0].start = &raw mut code as *const rt::c_void;
        code_pages[0].length_in_bytes = code_length * size_of::<usize>();
        // Pretend that it takes 5 instructions to set up the frame in js_entry.
        entry_stubs.js_entry_stub.code.start = (&raw mut code as *mut usize).add(10) as *const rt::c_void;
        entry_stubs.js_entry_stub.code.length_in_bytes = 10 * size_of::<usize>();
        rt::local!(stack, [usize; 10]);
        let stack_base = (stack as *mut usize).add(rt::len(stack)) as *mut rt::c_void;
        (*stack)[0] = 101;
        (*stack)[1] = 111;
        (*stack)[2] = 121;
        (*stack)[3] = 131;
        (*stack)[4] = 141;
        // Here's where the saved fp would be. We are not going to be
        // unwinding so we do not need to set it up correctly.
        (*stack)[5] = 151;
        (*stack)[6] = 100; // Return address into C++ code.
        (*stack)[7] = 303; // Here's where the saved SP would be.
        (*stack)[8] = 404;
        (*stack)[9] = 505;
        (*register_state).sp = &raw mut (*stack)[5] as *mut rt::c_void;
        (*register_state).fp = &raw mut (*stack)[9] as *mut rt::c_void;
        // Put the current PC inside of js_entry, before the frame is set up.
        let mut jsentry_pc_value = (&raw mut code as *mut usize).add(12);
        (*register_state).pc = jsentry_pc_value as *mut rt::c_void;
        let mut unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            register_state,
            stack_base,
        );
        check!(!unwound, c"!unwound");
        // The register state should not change when unwinding fails.
        check_eq_value_register!(
            &raw mut (*stack)[9],
            (*register_state).fp,
            c"reinterpret_cast<void*>(&stack[9]) == register_state.fp"
        );
        check_eq_value_register!(
            &raw mut (*stack)[5],
            (*register_state).sp,
            c"reinterpret_cast<void*>(&stack[5]) == register_state.sp"
        );
        let _cmp = cmp_eq_impl_ptr_3::<usize, rt::c_void>(jsentry_pc_value, (*register_state).pc);
        rt::check!(_cmp, v8_fatal, c"jsentry_pc_value == register_state.pc");
        // Change the PC to a few instructions later, after the frame is set up.
        jsentry_pc_value = (&raw mut code as *mut usize).add(16);
        (*register_state).pc = jsentry_pc_value as *mut rt::c_void;
        unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            register_state,
            stack_base,
        );
        // TODO(petermarshall): More precisely check position within js_entry rather
        // than just assuming the frame is unreadable.
        check!(!unwound, c"!unwound");
        // The register state should not change when unwinding fails.
        check_eq_value_register!(
            &raw mut (*stack)[9],
            (*register_state).fp,
            c"reinterpret_cast<void*>(&stack[9]) == register_state.fp"
        );
        check_eq_value_register!(
            &raw mut (*stack)[5],
            (*register_state).sp,
            c"reinterpret_cast<void*>(&stack[5]) == register_state.sp"
        );
        let _cmp = cmp_eq_impl_ptr_3::<usize, rt::c_void>(jsentry_pc_value, (*register_state).pc);
        rt::check!(_cmp, v8_fatal, c"jsentry_pc_value == register_state.pc");
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_BEFORE_FRAME_FAIL_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_js_entry_before_frame_fail_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_BEFORE_FRAME_FAIL_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                333,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                333,
            ),
            UniquePtrUnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest>::new_unwinder_code_pages_test_unwind_js_entry_before_frame_fail_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_BEFORE_FRAME_FAIL_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // If the PC is within js_entry but we haven't set up the frame yet, then we
        // cannot unwind.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_BEFORE_FRAME_FAIL_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Creates a fake stack with two JS frames on top of a C++ frame and checks that
/// the unwinder correctly unwinds past the JS frames and returns the C++ frame's
/// details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let mut entry_stubs = v8_isolate::Isolate::get_js_entry_stubs(isolate);
        let mut code_pages = rt::room!([MemoryRange; 1]);
        rt::construct_array(&raw mut code_pages as *mut MemoryRange, rt::len(&raw const code_pages), |e_1| {
            *e_1 = MemoryRange::new()
        });
        let pages_length: usize = 1;
        rt::object!(register_state = RegisterState::construct());
        // Use a fake code range so that we can initialize it to 0s.
        let code_length: usize = 40;
        let mut code: [usize; 40] = [0; 40];
        code_pages[0].start = &raw mut code as *const rt::c_void;
        code_pages[0].length_in_bytes = code_length * size_of::<usize>();
        // Our fake stack has three frames - one C++ frame and two JS frames (on top).
        // The stack grows from high addresses to low addresses.
        rt::local!(stack, [usize; (5 + JS_ENTRY_FRAME_SPACE) as usize]);
        let stack_base = (stack as *mut usize).add(rt::len(stack)) as *mut rt::c_void;
        (*stack)[0] = 101;
        (*stack)[1] = 111;
        (*stack)[2] = (stack as *mut usize).add(5) as usize; // saved FP.
        // The fake return address is in the JS code range.
        let jsentry_pc = (&raw mut code as *mut usize).add(10) as *const rt::c_void;
        (*stack)[3] = jsentry_pc as usize;
        (*stack)[4] = 141;
        build_js_entry_stack(&raw mut (*stack)[5]);
        (*register_state).sp = stack as *mut rt::c_void;
        (*register_state).fp = (stack as *mut usize).add(2) as *mut rt::c_void;
        // Put the current PC inside of the code range so it looks valid.
        (*register_state).pc = (&raw mut code as *mut usize).add(30) as *mut rt::c_void;
        // Put the PC in the JSEntryRange.
        entry_stubs.js_entry_stub.code.start = jsentry_pc;
        entry_stubs.js_entry_stub.code.length_in_bytes = size_of::<usize>();
        let unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
        check_eq_value_register!(
            (*stack)[5],
            (*register_state).fp,
            c"reinterpret_cast<void*>(stack[top_of_js_entry + kFPOffset]) == register_state.fp"
        );
        check_eq_value_register!(
            (*stack)[6],
            (*register_state).pc,
            c"reinterpret_cast<void*>(stack[top_of_js_entry + kPCOffset]) == register_state.pc"
        );
        check_eq_value_register!(
            (*stack)[7],
            (*register_state).sp,
            c"reinterpret_cast<void*>(stack[top_of_js_entry + kSPOffset]) == register_state.sp"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_TWO_JS_FRAMES_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_two_js_frames_success_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_TWO_JS_FRAMES_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_TwoJSFrames_Success_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    396,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                396,
            ),
            UniquePtrUnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest>::new_unwinder_code_pages_test_unwind_two_js_frames_success_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_TWO_JS_FRAMES_SUCCESS_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Creates a fake stack with two JS frames on top of a C++ frame and checks that
        // the unwinder correctly unwinds past the JS frames and returns the C++ frame's
        // details.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_TWO_JS_FRAMES_SUCCESS_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// If the PC is in js_entry then the frame might not be set up correctly, meaning
/// we can't unwind the stack properly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let i_isolate = isolate as *mut Isolate;
        let entry_stubs = v8_isolate::Isolate::get_js_entry_stubs(isolate);
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages as *mut MemoryRange, rt::len(code_pages), |e_1| *e_1 = MemoryRange::new());
        let pages_length =
            v8_isolate::Isolate::copy_code_pages(isolate, rt::len(code_pages), code_pages as *mut MemoryRange);
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::object!(register_state = RegisterState::construct());
        let js_entry = Builtins::code_handle(Isolate::builtins(i_isolate), builtin::JSEntry).deref();
        let start = Code::instruction_start(js_entry.arrow()) as *mut u8;
        (*register_state).pc = start.add(10) as *mut rt::c_void;
        let unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            code_pages as *const MemoryRange,
            register_state,
            *FAKE_STACK_BASE.p(),
        );
        check!(!unwound, c"!unwound");
        // The register state should not change when unwinding fails.
        check_null!((*register_state).fp, c"(register_state.fp) == nullptr");
        check_null!((*register_state).sp, c"(register_state.sp) == nullptr");
        let _cmp = cmp_eq_impl_ptr_3::<u8, rt::c_void>(start.add(10), (*register_state).pc);
        rt::check!(_cmp, v8_fatal, c"start + 10 == register_state.pc");
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_FAIL_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_js_entry_fail_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_FAIL_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_JSEntry_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                450,
            ),
            UniquePtrUnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest>::new_unwinder_code_pages_test_unwind_js_entry_fail_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_FAIL_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // If the PC is in js_entry then the frame might not be set up correctly, meaning
        // we can't unwind the stack properly.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest),
    pub setup:
        unsafe fn(*mut UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_FAIL_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Tries to unwind a middle frame (i.e not a js_entry frame) first with a wrong
/// stack base, and then with the correct one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let entry_stubs = v8_isolate::Isolate::get_js_entry_stubs(isolate);
        let mut code_pages = rt::room!([MemoryRange; 1]);
        rt::construct_array(&raw mut code_pages as *mut MemoryRange, rt::len(&raw const code_pages), |e_1| {
            *e_1 = MemoryRange::new()
        });
        let pages_length: usize = 1;
        rt::object!(register_state = RegisterState::construct());
        let code_length: usize = 10;
        let mut code: [usize; 10] = [0; 10];
        code_pages[0].start = &raw mut code as *const rt::c_void;
        code_pages[0].length_in_bytes = code_length * size_of::<usize>();
        let mut stack = rt::room!([usize; 3]);
        stack[0] = (&raw mut stack as *mut usize).add(2) as usize; // saved FP.
        stack[1] = 202; // saved PC.
        stack[2] = 303; // saved SP.
        (*register_state).sp = &raw mut stack as *mut rt::c_void;
        (*register_state).fp = &raw mut stack as *mut rt::c_void;
        (*register_state).pc = &raw mut code as *mut rt::c_void;
        let wrong_stack_base =
            (&raw mut stack as *mut usize as usize).wrapping_sub(size_of::<usize>()) as *mut rt::c_void;
        let mut unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            register_state,
            wrong_stack_base,
        );
        check!(!unwound, c"!unwound");
        // Correct the stack base and unwinding should succeed.
        let correct_stack_base = (&raw mut stack as *mut usize).add(arraysize!(stack)) as *mut rt::c_void;
        unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            register_state,
            correct_stack_base,
        );
        check!(unwound, c"unwound");
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_BASIC_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_stack_bounds_basic_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_BASIC_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_StackBounds_Basic_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    477,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                477,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                477,
            ),
            UniquePtrUnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest>::new_unwinder_code_pages_test_unwind_stack_bounds_basic_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_BASIC_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Tries to unwind a middle frame (i.e not a js_entry frame) first with a wrong
        // stack base, and then with the correct one.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_BASIC_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let mut entry_stubs = v8_isolate::Isolate::get_js_entry_stubs(isolate);
        let mut code_pages = rt::room!([MemoryRange; 1]);
        rt::construct_array(&raw mut code_pages as *mut MemoryRange, rt::len(&raw const code_pages), |e_1| {
            *e_1 = MemoryRange::new()
        });
        let pages_length: usize = 1;
        rt::object!(register_state = RegisterState::construct());
        // Use a fake code range so that we can initialize it to 0s.
        let code_length: usize = 40;
        let mut code: [usize; 40] = [0; 40];
        code_pages[0].start = &raw mut code as *const rt::c_void;
        code_pages[0].length_in_bytes = code_length * size_of::<usize>();
        // Our fake stack has two frames - one C++ frame and one JS frame (on top).
        // The stack grows from high addresses to low addresses.
        rt::local!(stack, [usize; (9 + JS_ENTRY_FRAME_SPACE) as usize]);
        let stack_base = (stack as *mut usize).add(rt::len(stack)) as *mut rt::c_void;
        (*stack)[0] = 101;
        (*stack)[1] = 111;
        (*stack)[2] = 121;
        (*stack)[3] = 131;
        (*stack)[4] = 141;
        (*stack)[5] = (stack as *mut usize).add(9) as usize; // saved FP.
        let jsentry_pc = (&raw mut code as *mut usize).add(20) as *const rt::c_void;
        (*stack)[6] = jsentry_pc as usize; // JS code.
        (*stack)[7] = 303; // saved SP.
        (*stack)[8] = 404;
        build_js_entry_stack(&raw mut (*stack)[9]);
        // Override FP and PC
        (*stack)[9] =
            (stack as *mut usize as usize).wrapping_add((9 + JS_ENTRY_FRAME_SPACE + 1) as usize * size_of::<usize>()); // saved FP (OOB).
        (*stack)[10] = (&raw mut code as *mut usize).add(20) as usize; // JS code.
        (*register_state).sp = stack as *mut rt::c_void;
        (*register_state).fp = (stack as *mut usize).add(5) as *mut rt::c_void;
        // Put the current PC inside of the code range so it looks valid.
        (*register_state).pc = (&raw mut code as *mut usize).add(30) as *mut rt::c_void;
        // Put the PC in the JSEntryRange.
        entry_stubs.js_entry_stub.code.start = jsentry_pc;
        entry_stubs.js_entry_stub.code.length_in_bytes = size_of::<usize>();
        // Unwind will fail because stack[9] FP points outside of the stack.
        let mut unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            register_state,
            stack_base,
        );
        check!(!unwound, c"!unwound");
        // Change the return address so that it is not in range. We will not range
        // check the stack's FP value because we have finished unwinding and the
        // contents of rbp does not necessarily have to be the FP in this case.
        (*stack)[10] = 202;
        unwound = Unwinder::try_unwind_v8_frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_WITH_UNWINDING_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_stack_bounds_with_unwinding_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_WITH_UNWINDING_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unwind_StackBounds_WithUnwinding_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                514,
            ),
            UniquePtrUnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest>::new_unwinder_code_pages_test_unwind_stack_bounds_with_unwinding_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_WITH_UNWINDING_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_WITH_UNWINDING_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        let pc: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let pages_length: usize = 0;
        let code_pages: *mut MemoryRange = std::ptr::null_mut::<MemoryRange>();
        check!(
            !Unwinder::pcis_in_v8(pages_length, code_pages, pc),
            c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_BAD_STATE_FAIL_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_bad_state_fail_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_BAD_STATE_FAIL_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PCIsInV8_BadState_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                577,
            ),
            UniquePtrUnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_bad_state_fail_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_BAD_STATE_FAIL_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest),
    pub setup:
        unsafe fn(*mut UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_BAD_STATE_FAIL_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let pc: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages as *mut MemoryRange, rt::len(code_pages), |e_1| *e_1 = MemoryRange::new());
        let pages_length =
            v8_isolate::Isolate::copy_code_pages(isolate, rt::len(code_pages), code_pages as *mut MemoryRange);
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        check!(
            !Unwinder::pcis_in_v8(pages_length, code_pages as *const MemoryRange, pc),
            c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_VALID_STATE_NULL_PC_FAIL_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_valid_state_null_pc_fail_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_VALID_STATE_NULL_PC_FAIL_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                585,
            ),
            UniquePtrUnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_valid_state_null_pc_fail_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_VALID_STATE_NULL_PC_FAIL_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_VALID_STATE_NULL_PC_FAIL_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_range_boundaries(
    pages_length: usize,
    code_pages: *mut MemoryRange,
    range_start: *mut u8,
    range_length: usize,
) {
    let mut pc = range_start.sub(1) as *mut rt::c_void;
    check!(
        !Unwinder::pcis_in_v8(pages_length, code_pages, pc),
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start as *mut rt::c_void;
    check!(Unwinder::pcis_in_v8(pages_length, code_pages, pc), c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)");
    pc = range_start.add(1) as *mut rt::c_void;
    check!(Unwinder::pcis_in_v8(pages_length, code_pages, pc), c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)");
    pc = range_start.add(range_length).sub(1) as *mut rt::c_void;
    check!(Unwinder::pcis_in_v8(pages_length, code_pages, pc), c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)");
    pc = range_start.add(range_length) as *mut rt::c_void;
    check!(
        !Unwinder::pcis_in_v8(pages_length, code_pages, pc),
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start.add(range_length).add(1) as *mut rt::c_void;
    check!(
        !Unwinder::pcis_in_v8(pages_length, code_pages, pc),
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages as *mut MemoryRange, rt::len(code_pages), |e_1| *e_1 = MemoryRange::new());
        let pages_length =
            v8_isolate::Isolate::copy_code_pages(isolate, rt::len(code_pages), code_pages as *mut MemoryRange);
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        for i in 0..pages_length {
            let range_start = (*(code_pages as *mut MemoryRange).add(i)).start as *mut u8;
            let range_length = (*(code_pages as *mut MemoryRange).add(i)).length_in_bytes;
            test_range_boundaries(pages_length, code_pages as *mut MemoryRange, range_start, range_length);
        }
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_ALL_CODE_PAGES_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_in_all_code_pages_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_ALL_CODE_PAGES_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PCIsInV8_InAllCodePages_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    615,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                615,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                615,
            ),
            UniquePtrUnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_in_all_code_pages_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_ALL_CODE_PAGES_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_ALL_CODE_PAGES_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// pcis_in_v8 doesn't check if the PC is in js_entry directly. It's assumed that
/// the CodeRange or EmbeddedCodeRange contain js_entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let i_isolate = isolate as *mut Isolate;
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages as *mut MemoryRange, rt::len(code_pages), |e_1| *e_1 = MemoryRange::new());
        let pages_length =
            v8_isolate::Isolate::copy_code_pages(isolate, rt::len(code_pages), code_pages as *mut MemoryRange);
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        let js_entry = Builtins::code_handle(Isolate::builtins(i_isolate), builtin::JSEntry).deref();
        let start = Code::instruction_start(js_entry.arrow()) as *mut u8;
        let length = Code::instruction_size(js_entry.arrow()) as usize;
        let mut pc = start as *mut rt::c_void;
        check!(
            Unwinder::pcis_in_v8(pages_length, code_pages as *const MemoryRange, pc),
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
        pc = start.add(1) as *mut rt::c_void;
        check!(
            Unwinder::pcis_in_v8(pages_length, code_pages as *const MemoryRange, pc),
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
        pc = start.add(length).sub(1) as *mut rt::c_void;
        check!(
            Unwinder::pcis_in_v8(pages_length, code_pages as *const MemoryRange, pc),
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_JS_ENTRY_RANGE_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_in_js_entry_range_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_JS_ENTRY_RANGE_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PCIsInV8_InJSEntryRange_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    634,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                634,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                634,
            ),
            UniquePtrUnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_in_js_entry_range_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_JS_ENTRY_RANGE_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // pcis_in_v8 doesn't check if the PC is in js_entry directly. It's assumed that
        // the CodeRange or EmbeddedCodeRange contain js_entry.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_JS_ENTRY_RANGE_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Large code objects can be allocated in large object space. Check that this is
/// inside the CodeRange.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = LocalContext::isolate(env);
        let i_isolate = isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::PAGE_SIZE + 1;
        check_gt!(
            instruction_size,
            MemoryChunkLayout::max_regular_code_object_size(),
            c"instruction_size > MemoryChunkLayout::MaxRegularCodeObjectSize()"
        );
        rt::scoped!(
            UniquePtrU8ArrayU8,
            instructions = UniquePtrU8ArrayU8::with_ptr(rt::operator_new(size_of::<[u8; 262145]>()) as *mut u8)
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = std::ptr::null_mut::<u8>();
        desc.unwinding_info_size = 0;
        desc.origin = std::ptr::null_mut::<Assembler>();
        let foo_code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(i_isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        check!(
            Heap::in_space(
                Isolate::heap(i_isolate),
                Code::instruction_stream(foo_code.arrow().arrow().arrow()).base,
                AllocationSpace::CODE_LO_SPACE
            ),
            c"i_isolate->heap()->InSpace(foo_code->instruction_stream(), CODE_LO_SPACE)"
        );
        let start = Code::instruction_start(foo_code.arrow().arrow().arrow()) as *mut u8;
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages as *mut MemoryRange, rt::len(code_pages), |e_3| *e_3 = MemoryRange::new());
        let pages_length =
            v8_isolate::Isolate::copy_code_pages(isolate, rt::len(code_pages), code_pages as *mut MemoryRange);
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        let pc = start as *mut rt::c_void;
        check!(
            Unwinder::pcis_in_v8(pages_length, code_pages as *const MemoryRange, pc),
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_LARGE_CODE_OBJECT_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_large_code_object_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_LARGE_CODE_OBJECT_CODE_PAGES_API_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PCIsInV8_LargeCodeObject_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    658,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                658,
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                658,
            ),
            UniquePtrUnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest>>(TestFactoryImplVtable::<UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_large_code_object_code_pages_api_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_LARGE_CODE_OBJECT_CODE_PAGES_API_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Large code objects can be allocated in large object space. Check that this is
        // inside the CodeRange.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITestVtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest),
    pub delete: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest),
    pub set_up: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest),
    pub tear_down: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest),
    pub test_body: unsafe fn(*mut UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest),
    pub setup: unsafe fn(
        *mut UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_LARGE_CODE_OBJECT_CODE_PAGES_API_TEST_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITestVtable {
        destroy: UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest::destroy,
        delete: |p0| unsafe {
            UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
