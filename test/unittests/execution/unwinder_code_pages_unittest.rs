// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/execution/unwinder-code-pages-unittest.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_isolate;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_unwinder::{JSEntryStubs, MemoryRange, RegisterState, Unwinder};
use crate::lib::algorithm::find_if_ptr;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrUnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest,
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
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_gt, check_le, check_null, cmp_lt_impl, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::common::globals::AllocationSpace;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::CodeBuilder;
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
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

macro_rules! check_eq_value_register {
    ($uiuntptr_value:expr, $register_value:expr, $text:literal) => {
        let _cmp = Ptr::new($uiuntptr_value as *mut rt::c_void) == $register_value;
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_eq_value_register;

/// How much the js_entry frame occupies in the stack.
pub const JS_ENTRY_FRAME_SPACE: i32 = 3;

/// Builds the stack from {stack} as x64 expects it.
/// TODO(solanes): Build the js_entry stack in the way the builtin builds it.
pub unsafe fn build_js_entry_stack(stack: Ptr<usize>) {
    *stack.add(0).m() = stack.add(0).raw() as usize; // saved FP.
    *stack.add(1).m() = 100; // Return address into C++ code.
    *stack.add(2).m() = stack.add(2).raw() as usize; // saved SP.
}

pub static FAKE_STACK_BASE: rt::Global<Ptr<rt::c_void>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        let entry_stubs = JSEntryStubs::new(); // Fields are initialized to nullptr.
        rt::object!(register_state = RegisterState::construct());
        let pages_length: usize = 0;
        let code_pages: Ptr<MemoryRange> = Ptr::null();
        let unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages,
            register_state,
            *FAKE_STACK_BASE.p(),
        );
        check!(!unwound, c"!unwound");
        // The register state should not change when unwinding fails.
        check_null!(register_state.fp, c"(register_state.fp) == nullptr");
        check_null!(register_state.sp, c"(register_state.sp) == nullptr");
        check_null!(register_state.pc, c"(register_state.pc) == nullptr");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_BadState_Fail_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 131)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 131), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 131), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest>::new_unwinder_code_pages_test_unwind_bad_state_fail_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_UNWIND_BAD_STATE_FAIL_CODE_PAGES_API_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindBadStateFailCodePagesAPITestVtable {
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

/// Unwind a middle JS frame (i.e not the js_entry one).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let i_isolate = isolate.cast::<Isolate>();
        let entry_stubs = isolate.get_js_entry_stubs();
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages.cast::<MemoryRange>(), rt::len(code_pages), |e_1| *e_1.m() = MemoryRange::new());
        let pages_length = isolate.copy_code_pages(rt::len(code_pages), code_pages.cast());
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::object!(register_state = RegisterState::construct());
        // {stack} here mocks the stack, where the top of the stack (i.e the lowest
        // addresses) are represented by lower indices.
        let mut stack = rt::room!([usize; 3]);
        let stack_base = stack.p().cast::<usize>().add(arraysize!(stack)).cast::<rt::c_void>();
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        stack[0] = stack.p().cast::<usize>().add(2).raw() as usize; // saved FP.
        stack[1] = 202; // Return address into C++ code.
        stack[2] = stack.p().cast::<usize>().add(2).raw() as usize; // saved SP.
        register_state.m().sp = stack.p().cast();
        register_state.m().fp = stack.p().cast();
        // Put the current PC inside of a valid builtin.
        let builtin = i_isolate.builtins().code_handle(builtin::StringEqual).deref();
        let offset: usize = 40;
        let _cmp = cmp_lt_impl(offset, builtin.instruction_size());
        rt::check!(_cmp, v8_fatal, c"offset < builtin->instruction_size()");
        register_state.m().pc = Ptr::new(builtin.instruction_start().wrapping_add(offset) as *mut rt::c_void);
        let unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.cast(),
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
        check_eq_value_register!(
            stack[0],
            register_state.fp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp"
        );
        check_eq_value_register!(
            stack[1],
            register_state.pc,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc"
        );
        check_eq_value_register!(
            stack[2],
            register_state.sp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_builtin_pc_in_middle_success_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_BuiltinPCInMiddle_Success_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 147), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest>::new_unwinder_code_pages_test_unwind_builtin_pc_in_middle_success_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_VTABLE
        ));
        // Unwind a middle JS frame (i.e not the js_entry one).
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindBuiltinPCInMiddleSuccessCodePagesAPITestVtable {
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

/// The unwinder should be able to unwind even if we haven't properly set up the
/// current frame, as long as there is another JS frame underneath us (i.e. as
/// long as the PC isn't in js_entry). This test puts the PC at the start
/// of a JS builtin and creates a fake js_entry frame before it on the stack. The
/// unwinder should be able to unwind to the C++ frame before the js_entry frame.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let i_isolate = isolate.cast::<Isolate>();
        let entry_stubs = isolate.get_js_entry_stubs();
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages.cast::<MemoryRange>(), rt::len(code_pages), |e_1| *e_1.m() = MemoryRange::new());
        rt::object!(register_state = RegisterState::construct());
        let code_length: usize = 40;
        let mut code: [usize; 40] = [0; 40];
        // We use add_code_range so that |code| is inserted in order.
        i_isolate.add_code_range(code.p().cast::<usize>().raw() as usize, code_length * size_of::<usize>());
        let pages_length = isolate.copy_code_pages(rt::len(code_pages), code_pages.cast());
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::local!(stack, [usize; 6]);
        let stack_base = stack.cast::<usize>().add(rt::len(stack)).cast::<rt::c_void>();
        stack.m()[0] = 101;
        // Return address into JS code. It doesn't matter that this is not actually in
        // js_entry, because we only check that for the top frame.
        stack.m()[1] = code.p().cast::<usize>().add(10).raw() as usize;
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        stack.m()[2] = stack.cast::<usize>().add(5).raw() as usize; // saved FP.
        stack.m()[3] = 303; // Return address into C++ code.
        stack.m()[4] = stack.cast::<usize>().add(4).raw() as usize;
        stack.m()[5] = 505;
        register_state.m().sp = stack.cast();
        register_state.m().fp = stack.cast::<usize>().add(2).cast(); // FP to the js_entry frame.
        // Put the current PC at the start of a valid builtin, so that we are setting
        // up the frame.
        let builtin = i_isolate.builtins().code_handle(builtin::StringEqual).deref();
        register_state.m().pc = Ptr::new(builtin.instruction_start() as *mut rt::c_void);
        let unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.cast(),
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
        check_eq_value_register!(
            stack[2],
            register_state.fp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp"
        );
        check_eq_value_register!(
            stack[3],
            register_state.pc,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc"
        );
        check_eq_value_register!(
            stack[4],
            register_state.sp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_AT_START_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_builtin_pc_at_start_success_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_AT_START_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_BuiltinPCAtStart_Success_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 193)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 193), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 193), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest>::new_unwinder_code_pages_test_unwind_builtin_pc_at_start_success_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNWINDER_CODE_PAGES_TEST_UNWIND_BUILTIN_PC_AT_START_SUCCESS_CODE_PAGES_API_TEST_VTABLE
        ));
        // The unwinder should be able to unwind even if we haven't properly set up the
        // current frame, as long as there is another JS frame underneath us (i.e. as
        // long as the PC isn't in js_entry). This test puts the PC at the start
        // of a JS builtin and creates a fake js_entry frame before it on the stack. The
        // unwinder should be able to unwind to the C++ frame before the js_entry frame.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindBuiltinPCAtStartSuccessCodePagesAPITestVtable {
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

pub static FOO_SOURCE: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"\n  function foo(a, b) {\n    let x = a * b;\n    let y = x ^ b;\n    let z = y / a;\n    return x + y - z;\n  };\n  %PrepareFunctionForOptimization(foo);\n  foo(1, 2);\n  foo(1, 2);\n  %OptimizeFunctionOnNextCall(foo);\n  foo(1, 2);\n".as_ptr()));

pub unsafe fn pages_contains_address(length: usize, pages: Ptr<MemoryRange>, search_address: usize) -> bool {
    let addr = Ptr::new(search_address as *mut u8);
    let it = find_if_ptr(pages, pages.add(length), move |r: MemoryRange| -> bool {
        let page_start = r.start.cast::<u8>();
        let page_end = page_start.add(r.length_in_bytes);
        addr >= page_start && addr < page_end
    });
    it != pages.add(length)
}

/// Check that we can unwind when the pc is within an optimized code object on
/// the V8 heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let i_isolate = isolate.cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let entry_stubs = isolate.get_js_entry_stubs();
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages.cast::<MemoryRange>(), rt::len(code_pages), |e_1| *e_1.m() = MemoryRange::new());
        rt::object!(register_state = RegisterState::construct());
        let mut stack = rt::room!([usize; 3]);
        let stack_base = stack.p().cast::<usize>().add(arraysize!(stack)).cast::<rt::c_void>();
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        stack[0] = stack.p().cast::<usize>().add(2).raw() as usize; // saved FP.
        stack[1] = 202; // Return address into C++ code.
        stack[2] = stack.p().cast::<usize>().add(2).raw() as usize; // saved SP.
        register_state.m().sp = stack.p().cast();
        register_state.m().fp = stack.p().cast();
        // Create an on-heap code object. Make sure we run the function so that it is
        // compiled and not just marked for lazy compilation.
        compile_run_str(*FOO_SOURCE.p());
        let local_foo = Local::<Function>::cast(
            Ptr::to(&mut env.local().global().get(env.local(), Local::from_local(v8_str(c"foo".p()))))
                .to_local_checked(),
        );
        let foo = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
            local_foo.deref(),
        ));
        // Put the current PC inside of the created code object.
        let code = foo.code(IsolateForSandbox::from_isolate(i_isolate));
        // We don't produce optimized code when run with --no-turbofan and
        // --no-maglev.
        if !code.is_optimized_code() {
            return;
        }
        // We don't want the offset too early or it could be the `push rbp`
        // instruction (which is not at the start of generated code, because the lazy
        // deopt check happens before frame setup).
        let offset = code.instruction_size().wrapping_sub(20) as usize;
        let _cmp = cmp_lt_impl(offset, code.instruction_size());
        rt::check!(_cmp, v8_fatal, c"offset < code->instruction_size()");
        let pc = code.instruction_start().wrapping_add(offset);
        register_state.m().pc = Ptr::new(pc as *mut rt::c_void);
        // Get code pages from the API now that the code obejct exists and check that
        // our code objects is on one of the pages.
        let pages_length = isolate.copy_code_pages(rt::len(code_pages), code_pages.cast());
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        check!(
            pages_contains_address(pages_length, code_pages.cast(), pc),
            c"PagesContainsAddress(pages_length, code_pages, pc)"
        );
        let unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.cast(),
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
        check_eq_value_register!(
            stack[0],
            register_state.fp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp"
        );
        check_eq_value_register!(
            stack[1],
            register_state.pc,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc"
        );
        check_eq_value_register!(
            stack[2],
            register_state.sp,
            c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_CODE_OBJECT_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_code_object_pc_in_middle_success_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_CODE_OBJECT_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 271), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest>::new_unwinder_code_pages_test_unwind_code_object_pc_in_middle_success_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNWINDER_CODE_PAGES_TEST_UNWIND_CODE_OBJECT_PC_IN_MIDDLE_SUCCESS_CODE_PAGES_API_TEST_VTABLE
        ));
        // Check that we can unwind when the pc is within an optimized code object on
        // the V8 heap.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindCodeObjectPCInMiddleSuccessCodePagesAPITestVtable {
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

/// If the PC is within js_entry but we haven't set up the frame yet, then we
/// cannot unwind.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let mut entry_stubs = isolate.get_js_entry_stubs();
        let mut code_pages = rt::room!([MemoryRange; 1]);
        rt::construct_array(code_pages.p().cast::<MemoryRange>(), rt::len(code_pages.p()), |e_1| {
            *e_1.m() = MemoryRange::new()
        });
        let pages_length: usize = 1;
        rt::object!(register_state = RegisterState::construct());
        let code_length: usize = 40;
        let mut code: [usize; 40] = [0; 40];
        code_pages[0].start = code.p().cast();
        code_pages[0].length_in_bytes = code_length * size_of::<usize>();
        // Pretend that it takes 5 instructions to set up the frame in js_entry.
        entry_stubs.js_entry_stub.code.start = code.p().cast::<usize>().add(10).cast();
        entry_stubs.js_entry_stub.code.length_in_bytes = 10 * size_of::<usize>();
        rt::local!(stack, [usize; 10]);
        let stack_base = stack.cast::<usize>().add(rt::len(stack)).cast::<rt::c_void>();
        stack.m()[0] = 101;
        stack.m()[1] = 111;
        stack.m()[2] = 121;
        stack.m()[3] = 131;
        stack.m()[4] = 141;
        // Here's where the saved fp would be. We are not going to be
        // unwinding so we do not need to set it up correctly.
        stack.m()[5] = 151;
        stack.m()[6] = 100; // Return address into C++ code.
        stack.m()[7] = 303; // Here's where the saved SP would be.
        stack.m()[8] = 404;
        stack.m()[9] = 505;
        register_state.m().sp = stack[5].p().cast();
        register_state.m().fp = stack[9].p().cast();
        // Put the current PC inside of js_entry, before the frame is set up.
        let mut jsentry_pc_value = code.p().cast::<usize>().add(12);
        register_state.m().pc = jsentry_pc_value.cast();
        let mut unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.p().cast(),
            register_state,
            stack_base,
        );
        check!(!unwound, c"!unwound");
        // The register state should not change when unwinding fails.
        let _cmp = stack[9].p().cast() == register_state.fp;
        rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(&stack[9]) == register_state.fp");
        let _cmp = stack[5].p().cast() == register_state.sp;
        rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(&stack[5]) == register_state.sp");
        let _cmp = jsentry_pc_value.cast() == register_state.pc;
        rt::check!(_cmp, v8_fatal, c"jsentry_pc_value == register_state.pc");
        // Change the PC to a few instructions later, after the frame is set up.
        jsentry_pc_value = code.p().cast::<usize>().add(16);
        register_state.m().pc = jsentry_pc_value.cast();
        unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.p().cast(),
            register_state,
            stack_base,
        );
        // TODO(petermarshall): More precisely check position within js_entry rather
        // than just assuming the frame is unreadable.
        check!(!unwound, c"!unwound");
        // The register state should not change when unwinding fails.
        let _cmp = stack[9].p().cast() == register_state.fp;
        rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(&stack[9]) == register_state.fp");
        let _cmp = stack[5].p().cast() == register_state.sp;
        rt::check!(_cmp, v8_fatal, c"reinterpret_cast<void*>(&stack[5]) == register_state.sp");
        let _cmp = jsentry_pc_value.cast() == register_state.pc;
        rt::check!(_cmp, v8_fatal, c"jsentry_pc_value == register_state.pc");
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_BEFORE_FRAME_FAIL_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_js_entry_before_frame_fail_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_BEFORE_FRAME_FAIL_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 333)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 333), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest>::new_unwinder_code_pages_test_unwind_js_entry_before_frame_fail_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_BEFORE_FRAME_FAIL_CODE_PAGES_API_TEST_VTABLE));
        // If the PC is within js_entry but we haven't set up the frame yet, then we
        // cannot unwind.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindJSEntryBeforeFrameFailCodePagesAPITestVtable {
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

/// Creates a fake stack with two JS frames on top of a C++ frame and checks that
/// the unwinder correctly unwinds past the JS frames and returns the C++ frame's
/// details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let mut entry_stubs = isolate.get_js_entry_stubs();
        let mut code_pages = rt::room!([MemoryRange; 1]);
        rt::construct_array(code_pages.p().cast::<MemoryRange>(), rt::len(code_pages.p()), |e_1| {
            *e_1.m() = MemoryRange::new()
        });
        let pages_length: usize = 1;
        rt::object!(register_state = RegisterState::construct());
        // Use a fake code range so that we can initialize it to 0s.
        let code_length: usize = 40;
        let mut code: [usize; 40] = [0; 40];
        code_pages[0].start = code.p().cast();
        code_pages[0].length_in_bytes = code_length * size_of::<usize>();
        // Our fake stack has three frames - one C++ frame and two JS frames (on top).
        // The stack grows from high addresses to low addresses.
        rt::local!(stack, [usize; (5 + JS_ENTRY_FRAME_SPACE) as usize]);
        let stack_base = stack.cast::<usize>().add(rt::len(stack)).cast::<rt::c_void>();
        stack.m()[0] = 101;
        stack.m()[1] = 111;
        stack.m()[2] = stack.cast::<usize>().add(5).raw() as usize; // saved FP.
        // The fake return address is in the JS code range.
        let jsentry_pc = code.p().cast::<usize>().add(10).cast::<rt::c_void>();
        stack.m()[3] = jsentry_pc.raw() as usize;
        stack.m()[4] = 141;
        build_js_entry_stack(stack[5].p());
        register_state.m().sp = stack.cast();
        register_state.m().fp = stack.cast::<usize>().add(2).cast();
        // Put the current PC inside of the code range so it looks valid.
        register_state.m().pc = code.p().cast::<usize>().add(30).cast();
        // Put the PC in the JSEntryRange.
        entry_stubs.js_entry_stub.code.start = jsentry_pc;
        entry_stubs.js_entry_stub.code.length_in_bytes = size_of::<usize>();
        let unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.p().cast(),
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
        check_eq_value_register!(
            stack[5],
            register_state.fp,
            c"reinterpret_cast<void*>(stack[top_of_js_entry + kFPOffset]) == register_state.fp"
        );
        check_eq_value_register!(
            stack[6],
            register_state.pc,
            c"reinterpret_cast<void*>(stack[top_of_js_entry + kPCOffset]) == register_state.pc"
        );
        check_eq_value_register!(
            stack[7],
            register_state.sp,
            c"reinterpret_cast<void*>(stack[top_of_js_entry + kSPOffset]) == register_state.sp"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_TWO_JS_FRAMES_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_two_js_frames_success_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_TWO_JS_FRAMES_SUCCESS_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_TwoJSFrames_Success_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 396)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 396), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 396), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest>::new_unwinder_code_pages_test_unwind_two_js_frames_success_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_UNWIND_TWO_JS_FRAMES_SUCCESS_CODE_PAGES_API_TEST_VTABLE));
        // Creates a fake stack with two JS frames on top of a C++ frame and checks that
        // the unwinder correctly unwinds past the JS frames and returns the C++ frame's
        // details.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindTwoJSFramesSuccessCodePagesAPITestVtable {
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

/// If the PC is in js_entry then the frame might not be set up correctly, meaning
/// we can't unwind the stack properly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let i_isolate = isolate.cast::<Isolate>();
        let entry_stubs = isolate.get_js_entry_stubs();
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages.cast::<MemoryRange>(), rt::len(code_pages), |e_1| *e_1.m() = MemoryRange::new());
        let pages_length = isolate.copy_code_pages(rt::len(code_pages), code_pages.cast());
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::object!(register_state = RegisterState::construct());
        let js_entry = i_isolate.builtins().code_handle(builtin::JSEntry).deref();
        let start = Ptr::new(js_entry.instruction_start() as *mut u8);
        register_state.m().pc = start.add(10).cast();
        let unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.cast(),
            register_state,
            *FAKE_STACK_BASE.p(),
        );
        check!(!unwound, c"!unwound");
        // The register state should not change when unwinding fails.
        check_null!(register_state.fp, c"(register_state.fp) == nullptr");
        check_null!(register_state.sp, c"(register_state.sp) == nullptr");
        let _cmp = start.add(10).cast() == register_state.pc;
        rt::check!(_cmp, v8_fatal, c"start + 10 == register_state.pc");
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_FAIL_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_js_entry_fail_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_FAIL_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_JSEntry_Fail_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 450)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 450), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 450), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest>::new_unwinder_code_pages_test_unwind_js_entry_fail_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_UNWIND_JS_ENTRY_FAIL_CODE_PAGES_API_TEST_VTABLE));
        // If the PC is in js_entry then the frame might not be set up correctly, meaning
        // we can't unwind the stack properly.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindJSEntryFailCodePagesAPITestVtable {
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

/// Tries to unwind a middle frame (i.e not a js_entry frame) first with a wrong
/// stack base, and then with the correct one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let entry_stubs = isolate.get_js_entry_stubs();
        let mut code_pages = rt::room!([MemoryRange; 1]);
        rt::construct_array(code_pages.p().cast::<MemoryRange>(), rt::len(code_pages.p()), |e_1| {
            *e_1.m() = MemoryRange::new()
        });
        let pages_length: usize = 1;
        rt::object!(register_state = RegisterState::construct());
        let code_length: usize = 10;
        let mut code: [usize; 10] = [0; 10];
        code_pages[0].start = code.p().cast();
        code_pages[0].length_in_bytes = code_length * size_of::<usize>();
        let mut stack = rt::room!([usize; 3]);
        stack[0] = stack.p().cast::<usize>().add(2).raw() as usize; // saved FP.
        stack[1] = 202; // saved PC.
        stack[2] = 303; // saved SP.
        register_state.m().sp = stack.p().cast();
        register_state.m().fp = stack.p().cast();
        register_state.m().pc = code.p().cast();
        let wrong_stack_base =
            Ptr::new((stack.p().cast::<usize>().raw() as usize).wrapping_sub(size_of::<usize>()) as *mut rt::c_void);
        let mut unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.p().cast(),
            register_state,
            wrong_stack_base,
        );
        check!(!unwound, c"!unwound");
        // Correct the stack base and unwinding should succeed.
        let correct_stack_base = stack.p().cast::<usize>().add(arraysize!(stack)).cast::<rt::c_void>();
        unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.p().cast(),
            register_state,
            correct_stack_base,
        );
        check!(unwound, c"unwound");
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_BASIC_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_stack_bounds_basic_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_BASIC_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_StackBounds_Basic_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 477)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 477), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 477), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest>::new_unwinder_code_pages_test_unwind_stack_bounds_basic_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_BASIC_CODE_PAGES_API_TEST_VTABLE));
        // Tries to unwind a middle frame (i.e not a js_entry frame) first with a wrong
        // stack base, and then with the correct one.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindStackBoundsBasicCodePagesAPITestVtable {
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
pub struct UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let mut entry_stubs = isolate.get_js_entry_stubs();
        let mut code_pages = rt::room!([MemoryRange; 1]);
        rt::construct_array(code_pages.p().cast::<MemoryRange>(), rt::len(code_pages.p()), |e_1| {
            *e_1.m() = MemoryRange::new()
        });
        let pages_length: usize = 1;
        rt::object!(register_state = RegisterState::construct());
        // Use a fake code range so that we can initialize it to 0s.
        let code_length: usize = 40;
        let mut code: [usize; 40] = [0; 40];
        code_pages[0].start = code.p().cast();
        code_pages[0].length_in_bytes = code_length * size_of::<usize>();
        // Our fake stack has two frames - one C++ frame and one JS frame (on top).
        // The stack grows from high addresses to low addresses.
        rt::local!(stack, [usize; (9 + JS_ENTRY_FRAME_SPACE) as usize]);
        let stack_base = stack.cast::<usize>().add(rt::len(stack)).cast::<rt::c_void>();
        stack.m()[0] = 101;
        stack.m()[1] = 111;
        stack.m()[2] = 121;
        stack.m()[3] = 131;
        stack.m()[4] = 141;
        stack.m()[5] = stack.cast::<usize>().add(9).raw() as usize; // saved FP.
        let jsentry_pc = code.p().cast::<usize>().add(20).cast::<rt::c_void>();
        stack.m()[6] = jsentry_pc.raw() as usize; // JS code.
        stack.m()[7] = 303; // saved SP.
        stack.m()[8] = 404;
        build_js_entry_stack(stack[9].p());
        // Override FP and PC
        stack.m()[9] = (stack.cast::<usize>().raw() as usize)
            .wrapping_add((9 + JS_ENTRY_FRAME_SPACE + 1) as usize * size_of::<usize>()); // saved FP (OOB).
        stack.m()[10] = code.p().cast::<usize>().add(20).raw() as usize; // JS code.
        register_state.m().sp = stack.cast();
        register_state.m().fp = stack.cast::<usize>().add(5).cast();
        // Put the current PC inside of the code range so it looks valid.
        register_state.m().pc = code.p().cast::<usize>().add(30).cast();
        // Put the PC in the JSEntryRange.
        entry_stubs.js_entry_stub.code.start = jsentry_pc;
        entry_stubs.js_entry_stub.code.length_in_bytes = size_of::<usize>();
        // Unwind will fail because stack[9] FP points outside of the stack.
        let mut unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.p().cast(),
            register_state,
            stack_base,
        );
        check!(!unwound, c"!unwound");
        // Change the return address so that it is not in range. We will not range
        // check the stack's FP value because we have finished unwinding and the
        // contents of rbp does not necessarily have to be the FP in this case.
        stack.m()[10] = 202;
        unwound = Unwinder::try_unwind_v8_frames(
            entry_stubs.p(),
            pages_length,
            code_pages.p().cast(),
            register_state,
            stack_base,
        );
        check!(unwound, c"unwound");
    }
}

pub static UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_WITH_UNWINDING_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_unwind_stack_bounds_with_unwinding_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_WITH_UNWINDING_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"Unwind_StackBounds_WithUnwinding_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 514)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 514), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 514), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest>::new_unwinder_code_pages_test_unwind_stack_bounds_with_unwinding_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNWINDER_CODE_PAGES_TEST_UNWIND_STACK_BOUNDS_WITH_UNWINDING_CODE_PAGES_API_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestUnwindStackBoundsWithUnwindingCodePagesAPITestVtable {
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
pub struct UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        let pc: Ptr<rt::c_void> = Ptr::null();
        let pages_length: usize = 0;
        let code_pages: Ptr<MemoryRange> = Ptr::null();
        check!(
            !Unwinder::pcis_in_v8(pages_length, code_pages, pc),
            c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_BAD_STATE_FAIL_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_bad_state_fail_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_BAD_STATE_FAIL_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PCIsInV8_BadState_Fail_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 577)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 577), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 577), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_bad_state_fail_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_BAD_STATE_FAIL_CODE_PAGES_API_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8BadStateFailCodePagesAPITestVtable {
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
pub struct UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let pc: Ptr<rt::c_void> = Ptr::null();
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages.cast::<MemoryRange>(), rt::len(code_pages), |e_1| *e_1.m() = MemoryRange::new());
        let pages_length = isolate.copy_code_pages(rt::len(code_pages), code_pages.cast());
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        check!(
            !Unwinder::pcis_in_v8(pages_length, code_pages.cast(), pc),
            c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_VALID_STATE_NULL_PC_FAIL_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_valid_state_null_pc_fail_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_VALID_STATE_NULL_PC_FAIL_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 585), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_valid_state_null_pc_fail_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_VALID_STATE_NULL_PC_FAIL_CODE_PAGES_API_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8ValidStateNullPCFailCodePagesAPITestVtable {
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

pub unsafe fn test_range_boundaries(
    pages_length: usize,
    code_pages: Ptr<MemoryRange>,
    range_start: Ptr<u8>,
    range_length: usize,
) {
    let mut pc = range_start.sub(1).cast::<rt::c_void>();
    check!(
        !Unwinder::pcis_in_v8(pages_length, code_pages, pc),
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start.cast();
    check!(Unwinder::pcis_in_v8(pages_length, code_pages, pc), c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)");
    pc = range_start.add(1).cast();
    check!(Unwinder::pcis_in_v8(pages_length, code_pages, pc), c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)");
    pc = range_start.add(range_length).sub(1).cast();
    check!(Unwinder::pcis_in_v8(pages_length, code_pages, pc), c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)");
    pc = range_start.add(range_length).cast();
    check!(
        !Unwinder::pcis_in_v8(pages_length, code_pages, pc),
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start.add(range_length).add(1).cast();
    check!(
        !Unwinder::pcis_in_v8(pages_length, code_pages, pc),
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages.cast::<MemoryRange>(), rt::len(code_pages), |e_1| *e_1.m() = MemoryRange::new());
        let pages_length = isolate.copy_code_pages(rt::len(code_pages), code_pages.cast());
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        for i in 0..pages_length {
            let range_start = code_pages.cast::<MemoryRange>().add(i).start.cast::<u8>();
            let range_length = code_pages.cast::<MemoryRange>().add(i).length_in_bytes;
            test_range_boundaries(pages_length, code_pages.cast(), range_start, range_length);
        }
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_ALL_CODE_PAGES_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_in_all_code_pages_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_ALL_CODE_PAGES_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PCIsInV8_InAllCodePages_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 615)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 615), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 615), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_in_all_code_pages_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_ALL_CODE_PAGES_CODE_PAGES_API_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8InAllCodePagesCodePagesAPITestVtable {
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

/// pcis_in_v8 doesn't check if the PC is in js_entry directly. It's assumed that
/// the CodeRange or EmbeddedCodeRange contain js_entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let i_isolate = isolate.cast::<Isolate>();
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages.cast::<MemoryRange>(), rt::len(code_pages), |e_1| *e_1.m() = MemoryRange::new());
        let pages_length = isolate.copy_code_pages(rt::len(code_pages), code_pages.cast());
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        let js_entry = i_isolate.builtins().code_handle(builtin::JSEntry).deref();
        let start = Ptr::new(js_entry.instruction_start() as *mut u8);
        let length = js_entry.instruction_size() as usize;
        let mut pc = start.cast::<rt::c_void>();
        check!(
            Unwinder::pcis_in_v8(pages_length, code_pages.cast(), pc),
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
        pc = start.add(1).cast();
        check!(
            Unwinder::pcis_in_v8(pages_length, code_pages.cast(), pc),
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
        pc = start.add(length).sub(1).cast();
        check!(
            Unwinder::pcis_in_v8(pages_length, code_pages.cast(), pc),
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_JS_ENTRY_RANGE_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_in_js_entry_range_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_JS_ENTRY_RANGE_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PCIsInV8_InJSEntryRange_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 634)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 634), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 634), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_in_js_entry_range_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_IN_JS_ENTRY_RANGE_CODE_PAGES_API_TEST_VTABLE));
        // pcis_in_v8 doesn't check if the PC is in js_entry directly. It's assumed that
        // the CodeRange or EmbeddedCodeRange contain js_entry.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8InJSEntryRangeCodePagesAPITestVtable {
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

/// Large code objects can be allocated in large object space. Check that this is
/// inside the CodeRange.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest {
    pub base: TestWithIsolate,
}

rt::derives!(UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest, base: TestWithIsolate);

impl UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = env.isolate();
        let i_isolate = isolate.cast::<Isolate>();
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size = NormalPage::PAGE_SIZE + 1;
        check_gt!(
            instruction_size,
            MemoryChunkLayout::max_regular_code_object_size(),
            c"instruction_size > MemoryChunkLayout::MaxRegularCodeObjectSize()"
        );
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[u8; 0]>, u8>,
            instructions = UniquePtrArray::<DefaultDeleteArray<[u8; 0]>, u8>::with_ptr(
                rt::operator_new_array(instruction_size as usize * size_of::<u8>()).cast()
            )
        );
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = Ptr::null();
        desc.unwinding_info_size = 0;
        desc.origin = Ptr::null();
        let foo_code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(i_isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        check!(
            i_isolate.heap_mut().in_space(foo_code.instruction_stream().base, AllocationSpace::CODE_LO_SPACE),
            c"i_isolate->heap()->InSpace(foo_code->instruction_stream(), CODE_LO_SPACE)"
        );
        let start = Ptr::new(foo_code.instruction_start() as *mut u8);
        rt::local!(code_pages, [MemoryRange; v8_isolate::Isolate::MIN_CODE_PAGES_BUFFER_SIZE]);
        rt::construct_array(code_pages.cast::<MemoryRange>(), rt::len(code_pages), |e_3| *e_3.m() = MemoryRange::new());
        let pages_length = isolate.copy_code_pages(rt::len(code_pages), code_pages.cast());
        check_le!(pages_length, rt::len(code_pages), c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        let pc = start.cast::<rt::c_void>();
        check!(
            Unwinder::pcis_in_v8(pages_length, code_pages.cast(), pc),
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }
}

pub static UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_LARGE_CODE_OBJECT_CODE_PAGES_API_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_unwinder_code_pages_test_pcis_in_v8_large_code_object_code_pages_api_test_test_info() {
    *UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_LARGE_CODE_OBJECT_CODE_PAGES_API_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UnwinderCodePagesTest".p(), rt::zeroed!(allocator<i8>))).0), c"PCIsInV8_LargeCodeObject_CodePagesAPI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 658)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 658), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".p(), 658), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest>(TestFactoryImpl::<UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest>::new_unwinder_code_pages_test_pcis_in_v8_large_code_object_code_pages_api_test())).0).release().cast())
    };
}

impl UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNWINDER_CODE_PAGES_TEST_PCIS_IN_V8_LARGE_CODE_OBJECT_CODE_PAGES_API_TEST_VTABLE));
        // Large code objects can be allocated in large object space. Check that this is
        // inside the CodeRange.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: UnwinderCodePagesTestPCIsInV8LargeCodeObjectCodePagesAPITestVtable {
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
