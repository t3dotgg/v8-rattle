// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-layout-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrCodeLayoutTestCodeLayoutWithUnwindingInfoTest, UniquePtrCodeLayoutTestCodeLayoutWithoutUnwindingInfoTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest {
    pub base: TestWithContext,
}

rt::derives!(CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest, base: TestWithContext);

impl CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        // "Hello, World!" in ASCII, padded to CODE_ALIGNMENT.
        let mut buffer_array: [u8; 16] =
            [0x48, 0x65, 0x6C, 0x6C, 0x6F, 0x2C, 0x20, 0x57, 0x6F, 0x72, 0x6C, 0x64, 0x21, 0xcc, 0xcc, 0xcc];
        let buffer = buffer_array[0].p();
        let buffer_size = rt::len(buffer_array.p()) as i32;
        let mut code_desc = CodeDesc::new();
        code_desc.buffer = buffer;
        code_desc.buffer_size = buffer_size;
        code_desc.instr_size = buffer_size;
        code_desc.safepoint_table_offset = buffer_size;
        code_desc.safepoint_table_size = 0;
        code_desc.handler_table_offset = buffer_size;
        code_desc.handler_table_size = 0;
        code_desc.constant_pool_offset = buffer_size;
        code_desc.constant_pool_size = 0;
        code_desc.jump_table_info_offset = buffer_size;
        code_desc.jump_table_info_size = 0;
        code_desc.code_comments_offset = buffer_size;
        code_desc.code_comments_size = 0;
        code_desc.reloc_offset = buffer_size;
        code_desc.reloc_size = 0;
        code_desc.unwinding_info = Ptr::null();
        code_desc.unwinding_info_size = 0;
        code_desc.origin = Ptr::null();
        let code: DirectHandle<Code> = {
            rt::local!(
                t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), code_desc.p(), CodeKind::FOR_TESTING)
            );
            <DirectHandle<Code>>::from_handle(t.build())
        };
        check!(!code.has_unwinding_info(), c"!code->has_unwinding_info()");
        check_eq!(code.instruction_size(), buffer_size, c"code->instruction_size() == buffer_size");
        check_eq!(
            0,
            rt::memcmp(
                Ptr::new(code.instruction_start() as *mut rt::c_void),
                buffer.cast::<rt::c_void>(),
                buffer_size as usize
            ),
            c"0 == memcmp(reinterpret_cast<void*>(code->instruction_start()), buffer, buffer_size)"
        );
        check_eq!(
            code.instruction_end().wrapping_sub(code.instruction_start()) as i32,
            buffer_size,
            c"static_cast<int>(code->instruction_end() - code->instruction_start()) == buffer_size"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeLayoutTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeLayoutWithoutUnwindingInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-layout-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 17)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-layout-unittest.cc".p(), 17), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-layout-unittest.cc".p(), 17), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeLayoutTestCodeLayoutWithoutUnwindingInfoTest>(TestFactoryImpl::<CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest>::new_code_layout_test_code_layout_without_unwinding_info_test())).0).release().cast())
    };
}

impl CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_LAYOUT_TEST_CODE_LAYOUT_WITHOUT_UNWINDING_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTestCodeLayoutWithoutUnwindingInfoTestVtable {
    pub destroy: unsafe fn(*mut CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest),
    pub delete: unsafe fn(*mut CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest),
    pub set_up: unsafe fn(*mut CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest),
    pub tear_down: unsafe fn(*mut CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest),
    pub test_body: unsafe fn(*mut CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest),
    pub setup: unsafe fn(*mut CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_LAYOUT_TEST_CODE_LAYOUT_WITHOUT_UNWINDING_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeLayoutTestCodeLayoutWithoutUnwindingInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeLayoutTestCodeLayoutWithoutUnwindingInfoTestVtable {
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
pub struct CodeLayoutTestCodeLayoutWithUnwindingInfoTest {
    pub base: TestWithContext,
}

rt::derives!(CodeLayoutTestCodeLayoutWithUnwindingInfoTest, base: TestWithContext);

impl CodeLayoutTestCodeLayoutWithUnwindingInfoTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(self)));
        // "Hello, World!" in ASCII, padded to CODE_ALIGNMENT.
        let mut buffer_array: [u8; 16] =
            [0x48, 0x65, 0x6C, 0x6C, 0x6F, 0x2C, 0x20, 0x57, 0x6F, 0x72, 0x6C, 0x64, 0x21, 0xcc, 0xcc, 0xcc];
        // "JavaScript" in ASCII.
        let mut unwinding_info_array: [u8; 10] = [0x4A, 0x61, 0x76, 0x61, 0x53, 0x63, 0x72, 0x69, 0x70, 0x74];
        let buffer = buffer_array[0].p();
        let buffer_size = rt::len(buffer_array.p()) as i32;
        let unwinding_info = unwinding_info_array[0].p();
        let unwinding_info_size = rt::len(unwinding_info_array.p()) as i32;
        let mut code_desc = CodeDesc::new();
        code_desc.buffer = buffer;
        code_desc.buffer_size = buffer_size;
        code_desc.instr_size = buffer_size;
        code_desc.safepoint_table_offset = buffer_size;
        code_desc.safepoint_table_size = 0;
        code_desc.handler_table_offset = buffer_size;
        code_desc.handler_table_size = 0;
        code_desc.constant_pool_offset = buffer_size;
        code_desc.constant_pool_size = 0;
        code_desc.jump_table_info_offset = buffer_size;
        code_desc.jump_table_info_size = 0;
        code_desc.code_comments_offset = buffer_size;
        code_desc.code_comments_size = 0;
        code_desc.reloc_offset = buffer_size;
        code_desc.reloc_size = 0;
        code_desc.unwinding_info = unwinding_info;
        code_desc.unwinding_info_size = unwinding_info_size;
        code_desc.origin = Ptr::null();
        let code: DirectHandle<Code> = {
            rt::local!(
                t = CodeBuilder::construct(TestWithIsolate::i_isolate(self), code_desc.p(), CodeKind::FOR_TESTING)
            );
            <DirectHandle<Code>>::from_handle(t.build())
        };
        check!(code.has_unwinding_info(), c"code->has_unwinding_info()");
        check_eq!(
            code.body_size(),
            buffer_size + unwinding_info_size,
            c"code->body_size() == buffer_size + unwinding_info_size"
        );
        check_eq!(
            0,
            rt::memcmp(
                Ptr::new(code.instruction_start() as *mut rt::c_void),
                buffer.cast::<rt::c_void>(),
                buffer_size as usize
            ),
            c"0 == memcmp(reinterpret_cast<void*>(code->instruction_start()), buffer, buffer_size)"
        );
        check_eq!(
            code.unwinding_info_size(),
            unwinding_info_size,
            c"code->unwinding_info_size() == unwinding_info_size"
        );
        check_eq!(
            rt::memcmp(
                Ptr::new(code.unwinding_info_start() as *mut rt::c_void),
                unwinding_info.cast::<rt::c_void>(),
                unwinding_info_size as usize
            ),
            0,
            c"memcmp(reinterpret_cast<void*>(code->unwinding_info_start()), unwinding_info, unwinding_info_size) == 0"
        );
        check_eq!(code.unwinding_info_end().wrapping_sub(code.instruction_start()) as i32, buffer_size + unwinding_info_size, c"static_cast<int>(code->unwinding_info_end() - code->instruction_start()) == buffer_size + unwinding_info_size");
    }
}

pub static CODE_LAYOUT_TEST_CODE_LAYOUT_WITH_UNWINDING_INFO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_code_layout_test_code_layout_with_unwinding_info_test_test_info() {
    *CODE_LAYOUT_TEST_CODE_LAYOUT_WITH_UNWINDING_INFO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CodeLayoutTest".p(), rt::zeroed!(allocator<i8>))).0), c"CodeLayoutWithUnwindingInfo".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/codegen/code-layout-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 65)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/codegen/code-layout-unittest.cc".p(), 65), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/code-layout-unittest.cc".p(), 65), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCodeLayoutTestCodeLayoutWithUnwindingInfoTest>(TestFactoryImpl::<CodeLayoutTestCodeLayoutWithUnwindingInfoTest>::new_code_layout_test_code_layout_with_unwinding_info_test())).0).release().cast())
    };
}

impl CodeLayoutTestCodeLayoutWithUnwindingInfoTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CODE_LAYOUT_TEST_CODE_LAYOUT_WITH_UNWINDING_INFO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTestCodeLayoutWithUnwindingInfoTestVtable {
    pub destroy: unsafe fn(*mut CodeLayoutTestCodeLayoutWithUnwindingInfoTest),
    pub delete: unsafe fn(*mut CodeLayoutTestCodeLayoutWithUnwindingInfoTest),
    pub set_up: unsafe fn(*mut CodeLayoutTestCodeLayoutWithUnwindingInfoTest),
    pub tear_down: unsafe fn(*mut CodeLayoutTestCodeLayoutWithUnwindingInfoTest),
    pub test_body: unsafe fn(*mut CodeLayoutTestCodeLayoutWithUnwindingInfoTest),
    pub setup: unsafe fn(*mut CodeLayoutTestCodeLayoutWithUnwindingInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CODE_LAYOUT_TEST_CODE_LAYOUT_WITH_UNWINDING_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<CodeLayoutTestCodeLayoutWithUnwindingInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeLayoutTestCodeLayoutWithUnwindingInfoTestVtable {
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
