// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/execution/unwinder-code-pages-unittest.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_local_handle::{
    Local_Context, Local_Function, Local_Object, Local_ObjectTemplate, Local_Value, MaybeLocal_Value,
};
use crate::include::v8_object::Object;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{JSEntryStubs, MemoryRange, RegisterState, Unwinder};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_void_ptr_void_ptr, CmpGTImpl_i32_i32, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::CODE_LO_SPACE;
use crate::src::copies::base::logging::CmpLTImpl_usize_i32;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_u8_array;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::handles::handles::{DirectHandle_Code, HandleScope};
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::objects::casting::Cast_JSFunction_d281;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::tagged::Tagged_Code;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::api::api_test_utils::{CompileRun, LocalContext, v8_str};
use crate::test_::unittests::copies::lib::__algorithm::find_if::find_if_MemoryRange_ptr_Lambda;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_040b_712_2040b, __Cr_make_unique_0481_712_90481, __Cr_make_unique_c726_712_1c726,
    __Cr_unique_ptr_0e67_592ff4be2c200e67, __Cr_unique_ptr_4130_04130, make_unique_1622, make_unique_47e3,
    make_unique_7231, make_unique_7a96, make_unique_7ec9, make_unique_8568, make_unique_b63d, make_unique_bcbf,
    make_unique_c67a, make_unique_e286, make_unique_ec48, unique_ptr_1701, unique_ptr_1be4, unique_ptr_5efd,
    unique_ptr_669b, unique_ptr_66d5, unique_ptr_6971, unique_ptr_949d, unique_ptr_aa75, unique_ptr_bbb2,
    unique_ptr_d007, unique_ptr_e459, unique_ptr_ed26,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_u8_ptr_void_ptr, CmpEQImpl_usize_ptr_void_ptr};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_8eb79, internal_SuiteApiResolver_TestWithIsolate_cab0e,
};
use crate::test_::unittests::test_utils::v8_TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// How much the JSEntry frame occupies in the stack.
pub const kJSEntryFrameSpace: i32 = 3;

// Builds the stack from {stack} as x64 expects it.
// TODO(solanes): Build the JSEntry stack in the way the builtin builds it.
pub unsafe fn BuildJSEntryStack(stack: *mut usize) {
    *stack.add(0) = stack.add(0) as usize;
    *stack.add(1) = 100;
    *stack.add(2) = stack.add(2) as usize;
}

pub static fake_stack_base: rt::Global<*const rt::c_void> = rt::Global::new(std::ptr::null::<rt::c_void>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let entry_stubs = JSEntryStubs::new();
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        let pages_length: usize = 0;
        let code_pages: *mut MemoryRange = std::ptr::null_mut::<MemoryRange>();
        let unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            code_pages,
            &raw mut register_state,
            *fake_stack_base.p(),
        );
        rt::check!(!unwound, V8_Fatal, c"!unwound");
        rt::check!(register_state.fp.is_null(), V8_Fatal, c"(register_state.fp) == nullptr");
        rt::check!(register_state.sp.is_null(), V8_Fatal, c"(register_state.sp) == nullptr");
        rt::check!(register_state.pc.is_null(), V8_Fatal, c"(register_state.pc) == nullptr");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed26);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_BadState_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                131,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                131,
            ),
            unique_ptr_ed26::release({
                *t_4.p() = make_unique_ec48();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_BadState_Fail_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let i_isolate = isolate as *mut Isolate;
        let entry_stubs = crate::include::v8_isolate::Isolate::GetJSEntryStubs(isolate);
        let mut code_pages: [MemoryRange; 32] = {
            rt::large!(v_1, [MemoryRange; 32]);
            rt::construct_array(v_1 as *mut MemoryRange, 32usize, |e_2| *e_2 = MemoryRange::new());
            *v_1
        };
        let pages_length = crate::include::v8_isolate::Isolate::CopyCodePages(
            isolate,
            size_of::<[i8; 32]>(),
            &raw mut code_pages as *mut MemoryRange,
        );
        let _cmp = CmpLEImpl_usize_usize(pages_length, size_of::<[i8; 32]>());
        rt::check!(_cmp, V8_Fatal, c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        // {stack} here mocks the stack, where the top of the stack (i.e the lowest
        // addresses) are represented by lower indices.
        let mut stack = rt::room!([usize; 3]);
        let stack_base = (&raw mut stack as *mut usize).add(size_of::<[i8; 3]>()) as *mut rt::c_void;
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        stack[0] = (&raw mut stack as *mut usize).add(2) as usize;
        stack[1] = 202;
        stack[2] = (&raw mut stack as *mut usize).add(2) as usize;
        register_state.sp = &raw mut stack as *mut rt::c_void;
        register_state.fp = &raw mut stack as *mut rt::c_void;
        // Put the current PC inside of a valid builtin.
        let builtin: Tagged_Code = Builtins::code_handle(Isolate::builtins(i_isolate), builtin::StringEqual).op_deref();
        let offset: usize = 40;
        let _cmp = CmpLTImpl_usize_i32(offset, Code::instruction_size(builtin.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"offset < builtin->instruction_size()");
        register_state.pc = Code::instruction_start(builtin.op_arrow()).wrapping_add(offset) as *mut rt::c_void;
        let unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            stack_base,
        );
        rt::check!(unwound, V8_Fatal, c"unwound");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(stack[0] as *mut rt::c_void, register_state.fp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(stack[1] as *mut rt::c_void, register_state.pc);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(stack[2] as *mut rt::c_void, register_state.sp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_66d5);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_BuiltinPCInMiddle_Success_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                147,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                147,
            ),
            unique_ptr_66d5::release({
                *t_4.p() = __Cr_make_unique_0481_712_90481();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_BuiltinPCInMiddle_Success_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let i_isolate = isolate as *mut Isolate;
        let entry_stubs = crate::include::v8_isolate::Isolate::GetJSEntryStubs(isolate);
        let mut code_pages: [MemoryRange; 32] = {
            rt::large!(v_1, [MemoryRange; 32]);
            rt::construct_array(v_1 as *mut MemoryRange, 32usize, |e_2| *e_2 = MemoryRange::new());
            *v_1
        };
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        let code_length: usize = 40;
        let mut code: [usize; 40] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0,
        ];
        // We use AddCodeRange so that |code| is inserted in order.
        Isolate::AddCodeRange(
            i_isolate,
            &raw mut code as *mut usize as usize,
            code_length.wrapping_mul(size_of::<usize>()),
        );
        let pages_length = crate::include::v8_isolate::Isolate::CopyCodePages(
            isolate,
            size_of::<[i8; 32]>(),
            &raw mut code_pages as *mut MemoryRange,
        );
        let _cmp = CmpLEImpl_usize_usize(pages_length, size_of::<[i8; 32]>());
        rt::check!(_cmp, V8_Fatal, c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::large!(stack, [usize; 6]);
        let stack_base = (stack as *mut usize).add(size_of::<[i8; 6]>()) as *mut rt::c_void;
        (*stack)[0] = 101;
        // Return address into JS code. It doesn't matter that this is not actually in
        // JSEntry, because we only check that for the top frame.
        (*stack)[1] = (&raw mut code as *mut usize).add(10) as usize;
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        (*stack)[2] = (stack as *mut usize).add(5) as usize;
        (*stack)[3] = 303;
        (*stack)[4] = (stack as *mut usize).add(4) as usize;
        (*stack)[5] = 505;
        register_state.sp = stack as *mut rt::c_void;
        register_state.fp = (stack as *mut usize).add(2) as *mut rt::c_void;
        // Put the current PC at the start of a valid builtin, so that we are setting
        // up the frame.
        let builtin: Tagged_Code = Builtins::code_handle(Isolate::builtins(i_isolate), builtin::StringEqual).op_deref();
        register_state.pc = Code::instruction_start(builtin.op_arrow()) as *mut rt::c_void;
        let unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            stack_base,
        );
        rt::check!(unwound, V8_Fatal, c"unwound");
        let _cmp = CmpEQImpl_void_ptr_void_ptr((*stack)[2] as *mut rt::c_void, register_state.fp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp");
        let _cmp = CmpEQImpl_void_ptr_void_ptr((*stack)[3] as *mut rt::c_void, register_state.pc);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc");
        let _cmp = CmpEQImpl_void_ptr_void_ptr((*stack)[4] as *mut rt::c_void, register_state.sp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa75);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_BuiltinPCAtStart_Success_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    193,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                193,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                193,
            ),
            unique_ptr_aa75::release({
                *t_4.p() = make_unique_7ec9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_BuiltinPCAtStart_Success_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

pub static foo_source: rt::Global<*const i8> = rt::Global::new(c"\n  function foo(a, b) {\n    let x = a * b;\n    let y = x ^ b;\n    let z = y / a;\n    return x + y - z;\n  };\n  %PrepareFunctionForOptimization(foo);\n  foo(1, 2);\n  foo(1, 2);\n  %OptimizeFunctionOnNextCall(foo);\n  foo(1, 2);\n".as_ptr());

pub unsafe fn PagesContainsAddress(length: usize, pages: *mut MemoryRange, search_address: usize) -> bool {
    let addr = search_address as *mut u8;
    let it = find_if_MemoryRange_ptr_Lambda(pages, pages.add(length), PagesContainsAddress_Lambda { addr });
    it != pages.add(length)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagesContainsAddress_Lambda {
    pub addr: *mut u8,
}

impl PagesContainsAddress_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, r: MemoryRange) -> bool {
        let page_start = r.start as *const u8;
        let page_end: *const u8 = page_start.add(r.length_in_bytes);
        (*this).addr as *const u8 >= page_start && ((*this).addr as *const u8) < page_end
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let i_isolate = isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let entry_stubs = crate::include::v8_isolate::Isolate::GetJSEntryStubs(isolate);
        let mut code_pages: [MemoryRange; 32] = {
            rt::large!(v_1, [MemoryRange; 32]);
            rt::construct_array(v_1 as *mut MemoryRange, 32usize, |e_2| *e_2 = MemoryRange::new());
            *v_1
        };
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        let mut stack = rt::room!([usize; 3]);
        let stack_base = (&raw mut stack as *mut usize).add(size_of::<[i8; 3]>()) as *mut rt::c_void;
        // Index on the stack for the topmost fp (i.e the one right before the C++
        // frame).
        stack[0] = (&raw mut stack as *mut usize).add(2) as usize;
        stack[1] = 202;
        stack[2] = (&raw mut stack as *mut usize).add(2) as usize;
        register_state.sp = &raw mut stack as *mut rt::c_void;
        register_state.fp = &raw mut stack as *mut rt::c_void;
        // Create an on-heap code object. Make sure we run the function so that it is
        // compiled and not just marked for lazy compilation.
        CompileRun(*foo_source.p());
        let local_foo =
            Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&LocalContext::local(&raw const env)))),
                LocalContext::local(&raw const env),
                Local_Value::new_String_(v8_str(c"foo".as_ptr())),
            )));
        let foo = Cast_JSFunction_d281(
            Utils::OpenDirectHandle_Function_ptr(Local_Function::op_deref(&raw const local_foo), false),
            SourceLocation::CurrentIfDebug(),
        );
        // Put the current PC inside of the created code object.
        let code = JSFunction::code(foo.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(i_isolate));
        // We don't produce optimized code when run with --no-turbofan and
        // --no-maglev.
        if !Code::is_optimized_code(code.op_arrow()) {
            return;
        }
        // We don't want the offset too early or it could be the `push rbp`
        // instruction (which is not at the start of generated code, because the lazy
        // deopt check happens before frame setup).
        let offset = Code::instruction_size(code.op_arrow()).wrapping_sub(20) as usize;
        let _cmp = CmpLTImpl_usize_i32(offset, Code::instruction_size(code.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"offset < code->instruction_size()");
        let pc: usize = Code::instruction_start(code.op_arrow()).wrapping_add(offset);
        register_state.pc = pc as *mut rt::c_void;
        // Get code pages from the API now that the code obejct exists and check that
        // our code objects is on one of the pages.
        let pages_length = crate::include::v8_isolate::Isolate::CopyCodePages(
            isolate,
            size_of::<[i8; 32]>(),
            &raw mut code_pages as *mut MemoryRange,
        );
        let _cmp = CmpLEImpl_usize_usize(pages_length, size_of::<[i8; 32]>());
        rt::check!(_cmp, V8_Fatal, c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::check!(
            PagesContainsAddress(pages_length, &raw mut code_pages as *mut MemoryRange, pc),
            V8_Fatal,
            c"PagesContainsAddress(pages_length, code_pages, pc)"
        );
        let unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            stack_base,
        );
        rt::check!(unwound, V8_Fatal, c"unwound");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(stack[0] as *mut rt::c_void, register_state.fp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index]) == register_state.fp");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(stack[1] as *mut rt::c_void, register_state.pc);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index + 1]) == register_state.pc");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(stack[2] as *mut rt::c_void, register_state.sp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[topmost_fp_index + 2]) == register_state.sp");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e459);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                271,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                271,
            ),
            unique_ptr_e459::release({
                *t_4.p() = __Cr_make_unique_c726_712_1c726();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_CodeObjectPCInMiddle_Success_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let mut entry_stubs = crate::include::v8_isolate::Isolate::GetJSEntryStubs(isolate);
        let mut code_pages: [MemoryRange; 1] = {
            let mut v_1 = rt::room!([MemoryRange; 1]);
            rt::construct_array(&raw mut v_1 as *mut MemoryRange, 1usize, |e_2| *e_2 = MemoryRange::new());
            v_1
        };
        let pages_length: usize = 1;
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        let code_length: usize = 40;
        let mut code: [usize; 40] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0,
        ];
        code_pages[0].start = &raw mut code as *const rt::c_void;
        code_pages[0].length_in_bytes = code_length.wrapping_mul(size_of::<usize>());
        // Pretend that it takes 5 instructions to set up the frame in JSEntry.
        entry_stubs.js_entry_stub.code.start = (&raw mut code as *mut usize).add(10) as *const rt::c_void;
        entry_stubs.js_entry_stub.code.length_in_bytes = 10 * size_of::<usize>();
        rt::large!(stack, [usize; 10]);
        let stack_base = (stack as *mut usize).add(size_of::<[i8; 10]>()) as *mut rt::c_void;
        (*stack)[0] = 101;
        (*stack)[1] = 111;
        (*stack)[2] = 121;
        (*stack)[3] = 131;
        (*stack)[4] = 141;
        (*stack)[5] = 151;
        // unwinding so we do not need to set it up correctly.
        (*stack)[6] = 100;
        (*stack)[7] = 303;
        (*stack)[8] = 404;
        (*stack)[9] = 505;
        register_state.sp = &raw mut (*stack)[5] as *mut rt::c_void;
        register_state.fp = &raw mut (*stack)[9] as *mut rt::c_void;
        // Put the current PC inside of JSEntry, before the frame is set up.
        let mut jsentry_pc_value: *mut usize = (&raw mut code as *mut usize).add(12);
        register_state.pc = jsentry_pc_value as *mut rt::c_void;
        let mut unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            stack_base,
        );
        rt::check!(!unwound, V8_Fatal, c"!unwound");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(&raw mut (*stack)[9] as *mut rt::c_void, register_state.fp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(&stack[9]) == register_state.fp");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(&raw mut (*stack)[5] as *mut rt::c_void, register_state.sp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(&stack[5]) == register_state.sp");
        let _cmp = CmpEQImpl_usize_ptr_void_ptr(jsentry_pc_value, register_state.pc);
        rt::check!(_cmp, V8_Fatal, c"jsentry_pc_value == register_state.pc");
        // Change the PC to a few instructions later, after the frame is set up.
        jsentry_pc_value = (&raw mut code as *mut usize).add(16);
        register_state.pc = jsentry_pc_value as *mut rt::c_void;
        unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            stack_base,
        );
        rt::check!(!unwound, V8_Fatal, c"!unwound");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(&raw mut (*stack)[9] as *mut rt::c_void, register_state.fp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(&stack[9]) == register_state.fp");
        let _cmp = CmpEQImpl_void_ptr_void_ptr(&raw mut (*stack)[5] as *mut rt::c_void, register_state.sp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(&stack[5]) == register_state.sp");
        let _cmp = CmpEQImpl_usize_ptr_void_ptr(jsentry_pc_value, register_state.pc);
        rt::check!(_cmp, V8_Fatal, c"jsentry_pc_value == register_state.pc");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1701);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    333,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                333,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                333,
            ),
            unique_ptr_1701::release({
                *t_4.p() = make_unique_e286();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_JSEntryBeforeFrame_Fail_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let mut entry_stubs = crate::include::v8_isolate::Isolate::GetJSEntryStubs(isolate);
        let mut code_pages: [MemoryRange; 1] = {
            let mut v_1 = rt::room!([MemoryRange; 1]);
            rt::construct_array(&raw mut v_1 as *mut MemoryRange, 1usize, |e_2| *e_2 = MemoryRange::new());
            v_1
        };
        let pages_length: usize = 1;
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        // Use a fake code range so that we can initialize it to 0s.
        let code_length: usize = 40;
        let mut code: [usize; 40] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0,
        ];
        code_pages[0].start = &raw mut code as *const rt::c_void;
        code_pages[0].length_in_bytes = code_length.wrapping_mul(size_of::<usize>());
        // Our fake stack has three frames - one C++ frame and two JS frames (on top).
        // The stack grows from high addresses to low addresses.
        rt::large!(stack, [usize; 8]);
        let stack_base = (stack as *mut usize).add(size_of::<[i8; 8]>()) as *mut rt::c_void;
        (*stack)[0] = 101;
        (*stack)[1] = 111;
        (*stack)[2] = (stack as *mut usize).add(5) as usize;
        // The fake return address is in the JS code range.
        let jsentry_pc = (&raw mut code as *mut usize).add(10) as *const rt::c_void;
        (*stack)[3] = jsentry_pc as usize;
        (*stack)[4] = 141;
        BuildJSEntryStack(&raw mut (*stack)[5]);
        register_state.sp = stack as *mut rt::c_void;
        register_state.fp = (stack as *mut usize).add(2) as *mut rt::c_void;
        // Put the current PC inside of the code range so it looks valid.
        register_state.pc = (&raw mut code as *mut usize).add(30) as *mut rt::c_void;
        // Put the PC in the JSEntryRange.
        entry_stubs.js_entry_stub.code.start = jsentry_pc;
        entry_stubs.js_entry_stub.code.length_in_bytes = size_of::<usize>();
        let unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            stack_base,
        );
        rt::check!(unwound, V8_Fatal, c"unwound");
        let _cmp = CmpEQImpl_void_ptr_void_ptr((*stack)[5] as *mut rt::c_void, register_state.fp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[top_of_js_entry + kFPOffset]) == register_state.fp");
        let _cmp = CmpEQImpl_void_ptr_void_ptr((*stack)[6] as *mut rt::c_void, register_state.pc);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[top_of_js_entry + kPCOffset]) == register_state.pc");
        let _cmp = CmpEQImpl_void_ptr_void_ptr((*stack)[7] as *mut rt::c_void, register_state.sp);
        rt::check!(_cmp, V8_Fatal, c"reinterpret_cast<void*>(stack[top_of_js_entry + kSPOffset]) == register_state.sp");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bbb2);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_TwoJSFrames_Success_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    396,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                396,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                396,
            ),
            unique_ptr_bbb2::release({
                *t_4.p() = make_unique_7231();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_TwoJSFrames_Success_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let i_isolate = isolate as *mut Isolate;
        let entry_stubs = crate::include::v8_isolate::Isolate::GetJSEntryStubs(isolate);
        let mut code_pages: [MemoryRange; 32] = {
            rt::large!(v_1, [MemoryRange; 32]);
            rt::construct_array(v_1 as *mut MemoryRange, 32usize, |e_2| *e_2 = MemoryRange::new());
            *v_1
        };
        let pages_length = crate::include::v8_isolate::Isolate::CopyCodePages(
            isolate,
            size_of::<[i8; 32]>(),
            &raw mut code_pages as *mut MemoryRange,
        );
        let _cmp = CmpLEImpl_usize_usize(pages_length, size_of::<[i8; 32]>());
        rt::check!(_cmp, V8_Fatal, c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        let js_entry: Tagged_Code = Builtins::code_handle(Isolate::builtins(i_isolate), builtin::JSEntry).op_deref();
        let start = Code::instruction_start(js_entry.op_arrow()) as *mut u8;
        register_state.pc = start.add(10) as *mut rt::c_void;
        let unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            *fake_stack_base.p(),
        );
        rt::check!(!unwound, V8_Fatal, c"!unwound");
        rt::check!(register_state.fp.is_null(), V8_Fatal, c"(register_state.fp) == nullptr");
        rt::check!(register_state.sp.is_null(), V8_Fatal, c"(register_state.sp) == nullptr");
        let _cmp = CmpEQImpl_u8_ptr_void_ptr(start.add(10), register_state.pc);
        rt::check!(_cmp, V8_Fatal, c"start + 10 == register_state.pc");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0e67_592ff4be2c200e67);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_JSEntry_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                450,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                450,
            ),
            __Cr_unique_ptr_0e67_592ff4be2c200e67::release({
                *t_4.p() = make_unique_b63d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_JSEntry_Fail_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let entry_stubs = crate::include::v8_isolate::Isolate::GetJSEntryStubs(isolate);
        let mut code_pages: [MemoryRange; 1] = {
            let mut v_1 = rt::room!([MemoryRange; 1]);
            rt::construct_array(&raw mut v_1 as *mut MemoryRange, 1usize, |e_2| *e_2 = MemoryRange::new());
            v_1
        };
        let pages_length: usize = 1;
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        let code_length: usize = 10;
        let mut code: [usize; 10] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        code_pages[0].start = &raw mut code as *const rt::c_void;
        code_pages[0].length_in_bytes = code_length.wrapping_mul(size_of::<usize>());
        let mut stack = rt::room!([usize; 3]);
        stack[0] = (&raw mut stack as *mut usize).add(2) as usize;
        stack[1] = 202;
        stack[2] = 303;
        register_state.sp = &raw mut stack as *mut rt::c_void;
        register_state.fp = &raw mut stack as *mut rt::c_void;
        register_state.pc = &raw mut code as *mut rt::c_void;
        let wrong_stack_base =
            (&raw mut stack as *mut usize as usize).wrapping_sub(size_of::<usize>()) as *mut rt::c_void;
        let mut unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            wrong_stack_base,
        );
        rt::check!(!unwound, V8_Fatal, c"!unwound");
        // Correct the stack base and unwinding should succeed.
        let correct_stack_base = (&raw mut stack as *mut usize).add(size_of::<[i8; 3]>()) as *mut rt::c_void;
        unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            correct_stack_base,
        );
        rt::check!(unwound, V8_Fatal, c"unwound");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6971);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_StackBounds_Basic_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    477,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                477,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                477,
            ),
            unique_ptr_6971::release({
                *t_4.p() = make_unique_1622();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_StackBounds_Basic_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let mut entry_stubs = crate::include::v8_isolate::Isolate::GetJSEntryStubs(isolate);
        let mut code_pages: [MemoryRange; 1] = {
            let mut v_1 = rt::room!([MemoryRange; 1]);
            rt::construct_array(&raw mut v_1 as *mut MemoryRange, 1usize, |e_2| *e_2 = MemoryRange::new());
            v_1
        };
        let pages_length: usize = 1;
        let mut register_state = rt::room!(RegisterState);
        RegisterState::ctor(&raw mut register_state);
        let _register_state = rt::guard(&raw mut register_state);
        // Use a fake code range so that we can initialize it to 0s.
        let code_length: usize = 40;
        let mut code: [usize; 40] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0,
        ];
        code_pages[0].start = &raw mut code as *const rt::c_void;
        code_pages[0].length_in_bytes = code_length.wrapping_mul(size_of::<usize>());
        // Our fake stack has two frames - one C++ frame and one JS frame (on top).
        // The stack grows from high addresses to low addresses.
        rt::large!(stack, [usize; 12]);
        let stack_base = (stack as *mut usize).add(size_of::<[i8; 12]>()) as *mut rt::c_void;
        (*stack)[0] = 101;
        (*stack)[1] = 111;
        (*stack)[2] = 121;
        (*stack)[3] = 131;
        (*stack)[4] = 141;
        (*stack)[5] = (stack as *mut usize).add(9) as usize;
        let jsentry_pc = (&raw mut code as *mut usize).add(20) as *const rt::c_void;
        (*stack)[6] = jsentry_pc as usize;
        (*stack)[7] = 303;
        (*stack)[8] = 404;
        BuildJSEntryStack(&raw mut (*stack)[9]);
        // Override FP and PC
        (*stack)[9] =
            (stack as *mut usize as usize).wrapping_add((9 + kJSEntryFrameSpace + 1) as usize * size_of::<usize>());
        (*stack)[10] = (&raw mut code as *mut usize).add(20) as usize;
        register_state.sp = stack as *mut rt::c_void;
        register_state.fp = (stack as *mut usize).add(5) as *mut rt::c_void;
        // Put the current PC inside of the code range so it looks valid.
        register_state.pc = (&raw mut code as *mut usize).add(30) as *mut rt::c_void;
        // Put the PC in the JSEntryRange.
        entry_stubs.js_entry_stub.code.start = jsentry_pc;
        entry_stubs.js_entry_stub.code.length_in_bytes = size_of::<usize>();
        // Unwind will fail because stack[9] FP points outside of the stack.
        let mut unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            stack_base,
        );
        rt::check!(!unwound, V8_Fatal, c"!unwound");
        // Change the return address so that it is not in range. We will not range
        // check the stack's FP value because we have finished unwinding and the
        // contents of rbp does not necessarily have to be the FP in this case.
        (*stack)[10] = 202;
        unwound = Unwinder::TryUnwindV8Frames(
            &raw const entry_stubs,
            pages_length,
            &raw mut code_pages as *const MemoryRange,
            &raw mut register_state,
            stack_base,
        );
        rt::check!(unwound, V8_Fatal, c"unwound");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_669b);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unwind_StackBounds_WithUnwinding_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                514,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                514,
            ),
            unique_ptr_669b::release({
                *t_4.p() = __Cr_make_unique_040b_712_2040b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_Unwind_StackBounds_WithUnwinding_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let pc: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let pages_length: usize = 0;
        let code_pages: *mut MemoryRange = std::ptr::null_mut::<MemoryRange>();
        rt::check!(
            !Unwinder::PCIsInV8(pages_length, code_pages, pc),
            V8_Fatal,
            c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5efd);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PCIsInV8_BadState_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                577,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                577,
            ),
            unique_ptr_5efd::release({
                *t_4.p() = make_unique_47e3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_PCIsInV8_BadState_Fail_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let pc: *mut rt::c_void = std::ptr::null_mut::<rt::c_void>();
        let mut code_pages: [MemoryRange; 32] = {
            rt::large!(v_1, [MemoryRange; 32]);
            rt::construct_array(v_1 as *mut MemoryRange, 32usize, |e_2| *e_2 = MemoryRange::new());
            *v_1
        };
        let pages_length = crate::include::v8_isolate::Isolate::CopyCodePages(
            isolate,
            size_of::<[i8; 32]>(),
            &raw mut code_pages as *mut MemoryRange,
        );
        let _cmp = CmpLEImpl_usize_usize(pages_length, size_of::<[i8; 32]>());
        rt::check!(_cmp, V8_Fatal, c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        rt::check!(
            !Unwinder::PCIsInV8(pages_length, &raw mut code_pages as *const MemoryRange, pc),
            V8_Fatal,
            c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d007);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                585,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_d007::release({
                *t_4.p() = make_unique_bcbf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_PCIsInV8_ValidStateNullPC_Fail_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

pub unsafe fn TestRangeBoundaries(
    pages_length: usize,
    code_pages: *mut MemoryRange,
    range_start: *mut u8,
    range_length: usize,
) {
    let mut pc = range_start.sub(1) as *mut rt::c_void;
    rt::check!(
        !Unwinder::PCIsInV8(pages_length, code_pages, pc),
        V8_Fatal,
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start as *mut rt::c_void;
    rt::check!(
        Unwinder::PCIsInV8(pages_length, code_pages, pc),
        V8_Fatal,
        c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start.add(1) as *mut rt::c_void;
    rt::check!(
        Unwinder::PCIsInV8(pages_length, code_pages, pc),
        V8_Fatal,
        c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start.add(range_length).sub(1) as *mut rt::c_void;
    rt::check!(
        Unwinder::PCIsInV8(pages_length, code_pages, pc),
        V8_Fatal,
        c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start.add(range_length) as *mut rt::c_void;
    rt::check!(
        !Unwinder::PCIsInV8(pages_length, code_pages, pc),
        V8_Fatal,
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
    pc = range_start.add(range_length).add(1) as *mut rt::c_void;
    rt::check!(
        !Unwinder::PCIsInV8(pages_length, code_pages, pc),
        V8_Fatal,
        c"!v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let mut code_pages: [MemoryRange; 32] = {
            rt::large!(v_1, [MemoryRange; 32]);
            rt::construct_array(v_1 as *mut MemoryRange, 32usize, |e_2| *e_2 = MemoryRange::new());
            *v_1
        };
        let pages_length = crate::include::v8_isolate::Isolate::CopyCodePages(
            isolate,
            size_of::<[i8; 32]>(),
            &raw mut code_pages as *mut MemoryRange,
        );
        let _cmp = CmpLEImpl_usize_usize(pages_length, size_of::<[i8; 32]>());
        rt::check!(_cmp, V8_Fatal, c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        for i in 0..pages_length {
            let range_start = (*(&raw mut code_pages as *mut MemoryRange).add(i)).start as *mut u8;
            let range_length = (*(&raw mut code_pages as *mut MemoryRange).add(i)).length_in_bytes;
            TestRangeBoundaries(pages_length, &raw mut code_pages as *mut MemoryRange, range_start, range_length);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_949d);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PCIsInV8_InAllCodePages_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    615,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                615,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                615,
            ),
            unique_ptr_949d::release({
                *t_4.p() = make_unique_7a96();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_PCIsInV8_InAllCodePages_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let i_isolate = isolate as *mut Isolate;
        let mut code_pages: [MemoryRange; 32] = {
            rt::large!(v_1, [MemoryRange; 32]);
            rt::construct_array(v_1 as *mut MemoryRange, 32usize, |e_2| *e_2 = MemoryRange::new());
            *v_1
        };
        let pages_length = crate::include::v8_isolate::Isolate::CopyCodePages(
            isolate,
            size_of::<[i8; 32]>(),
            &raw mut code_pages as *mut MemoryRange,
        );
        let _cmp = CmpLEImpl_usize_usize(pages_length, size_of::<[i8; 32]>());
        rt::check!(_cmp, V8_Fatal, c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        let js_entry: Tagged_Code = Builtins::code_handle(Isolate::builtins(i_isolate), builtin::JSEntry).op_deref();
        let start = Code::instruction_start(js_entry.op_arrow()) as *mut u8;
        let length = Code::instruction_size(js_entry.op_arrow()) as usize;
        let mut pc = start as *mut rt::c_void;
        rt::check!(
            Unwinder::PCIsInV8(pages_length, &raw mut code_pages as *const MemoryRange, pc),
            V8_Fatal,
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
        pc = start.add(1) as *mut rt::c_void;
        rt::check!(
            Unwinder::PCIsInV8(pages_length, &raw mut code_pages as *const MemoryRange, pc),
            V8_Fatal,
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
        pc = start.add(length).sub(1) as *mut rt::c_void;
        rt::check!(
            Unwinder::PCIsInV8(pages_length, &raw mut code_pages as *const MemoryRange, pc),
            V8_Fatal,
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4130_04130);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PCIsInV8_InJSEntryRange_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    634,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                634,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                634,
            ),
            __Cr_unique_ptr_4130_04130::release({
                *t_4.p() = make_unique_8568();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_PCIsInV8_InJSEntryRange_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test_vtable {
    pub destroy: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test),
    pub delete: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test),
    pub SetUp: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test),
    pub TearDown: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test),
    pub TestBody: unsafe fn(*mut UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test),
    pub Setup: unsafe fn(
        *mut UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test_VTABLE: rt::Const<(
    rt::VTable<UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test_vtable {
        destroy: UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test::dtor,
        delete: |p0| unsafe {
            UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let mut env = rt::room!(LocalContext);
        LocalContext::ctor(
            &raw mut env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _env = rt::guard(&raw mut env);
        let isolate = LocalContext::isolate(&raw const env);
        let i_isolate = isolate as *mut Isolate;
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        // Create a big function that ends up in CODE_LO_SPACE.
        let instruction_size: i32 = NormalPage::kPageSize + 1;
        let _cmp = CmpGTImpl_i32_i32(instruction_size, MemoryChunkLayout::MaxRegularCodeObjectSize());
        rt::check!(_cmp, V8_Fatal, c"instruction_size > MemoryChunkLayout::MaxRegularCodeObjectSize()");
        let mut instructions =
            unique_ptr_u8_array::new_u8_ptr_1296(rt::operator_new(size_of::<[u8; 262145]>()) as *mut u8);
        let _instructions = rt::guard(&raw mut instructions);
        let mut desc = CodeDesc::new();
        desc.buffer = instructions.get();
        desc.buffer_size = instruction_size;
        desc.instr_size = instruction_size;
        desc.reloc_size = 0;
        desc.constant_pool_size = 0;
        desc.unwinding_info = std::ptr::null_mut::<u8>();
        desc.unwinding_info_size = 0;
        desc.origin = std::ptr::null_mut::<Assembler>();
        let foo_code: DirectHandle_Code = {
            let mut t_2 = rt::room!(Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(&raw mut t_2, i_isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle_Code::new_Code(Factory_CodeBuilder::Build(&raw mut t_2))
        };
        rt::check!(
            Heap::InSpace(
                Isolate::heap(i_isolate),
                Code::instruction_stream(foo_code.op_arrow().op_arrow().op_arrow()).base,
                CODE_LO_SPACE
            ),
            V8_Fatal,
            c"i_isolate->heap()->InSpace(foo_code->instruction_stream(), CODE_LO_SPACE)"
        );
        let start = Code::instruction_start(foo_code.op_arrow().op_arrow().op_arrow()) as *mut u8;
        let mut code_pages: [MemoryRange; 32] = {
            rt::large!(v_3, [MemoryRange; 32]);
            rt::construct_array(v_3 as *mut MemoryRange, 32usize, |e_4| *e_4 = MemoryRange::new());
            *v_3
        };
        let pages_length = crate::include::v8_isolate::Isolate::CopyCodePages(
            isolate,
            size_of::<[i8; 32]>(),
            &raw mut code_pages as *mut MemoryRange,
        );
        let _cmp = CmpLEImpl_usize_usize(pages_length, size_of::<[i8; 32]>());
        rt::check!(_cmp, V8_Fatal, c"pages_length <= (sizeof(ArraySizeHelper(code_pages)))");
        let pc = start as *mut rt::c_void;
        rt::check!(
            Unwinder::PCIsInV8(pages_length, &raw mut code_pages as *const MemoryRange, pc),
            V8_Fatal,
            c"v8::Unwinder::PCIsInV8(pages_length, code_pages, pc)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test_test_info_() {
    *UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1be4);
        string::ctor_0(t_1.p(), c"UnwinderCodePagesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PCIsInV8_LargeCodeObject_CodePagesAPI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    658,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                658,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/execution/unwinder-code-pages-unittest.cc".as_ptr(),
                658,
            ),
            unique_ptr_1be4::release({
                *t_4.p() = make_unique_c67a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UnwinderCodePagesTest_PCIsInV8_LargeCodeObject_CodePagesAPI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}
