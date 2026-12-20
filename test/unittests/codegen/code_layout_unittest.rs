// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-layout-unittest.cc

use crate::lib::memory::{
    UniquePtrCodeLayoutTestCodeLayoutWithUnwindingInfoTest, UniquePtrCodeLayoutTestCodeLayoutWithoutUnwindingInfoTest,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // "Hello, World!" in ASCII, padded to CODE_ALIGNMENT.
        let mut buffer_array: [u8; 16] =
            [0x48, 0x65, 0x6C, 0x6C, 0x6F, 0x2C, 0x20, 0x57, 0x6F, 0x72, 0x6C, 0x64, 0x21, 0xcc, 0xcc, 0xcc];
        let buffer = &raw mut buffer_array[0];
        let buffer_size = size_of::<[u8; 16]>() as i32;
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
        code_desc.unwinding_info = std::ptr::null_mut::<u8>();
        code_desc.unwinding_info_size = 0;
        code_desc.origin = std::ptr::null_mut::<Assembler>();
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const code_desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        check!(!Code::has_unwinding_info(code.arrow().arrow().arrow()), c"!code->has_unwinding_info()");
        check_eq!(
            Code::instruction_size(code.arrow().arrow().arrow()),
            buffer_size,
            c"code->instruction_size() == buffer_size"
        );
        check_eq!(
            0,
            rt::memcmp(
                Code::instruction_start(code.arrow().arrow().arrow()) as *mut rt::c_void,
                buffer as *const rt::c_void,
                buffer_size as usize
            ),
            c"0 == memcmp(reinterpret_cast<void*>(code->instruction_start()), buffer, buffer_size)"
        );
        check_eq!(
            Code::instruction_end(code.arrow().arrow().arrow())
                .wrapping_sub(Code::instruction_start(code.arrow().arrow().arrow())) as i32,
            buffer_size,
            c"static_cast<int>(code->instruction_end() - code->instruction_start()) == buffer_size"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeLayoutTestCodeLayoutWithoutUnwindingInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeLayoutTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeLayoutWithoutUnwindingInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrCodeLayoutTestCodeLayoutWithoutUnwindingInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest>>(TestFactoryImplVtable::<CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest>::new_code_layout_test_code_layout_without_unwinding_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_LAYOUT_TEST_CODE_LAYOUT_WITHOUT_UNWINDING_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CodeLayoutTestCodeLayoutWithoutUnwindingInfoTestVtable {
        destroy: CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest::destroy,
        delete: |p0| unsafe {
            CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeLayoutTestCodeLayoutWithoutUnwindingInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTestCodeLayoutWithUnwindingInfoTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl CodeLayoutTestCodeLayoutWithUnwindingInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // "Hello, World!" in ASCII, padded to CODE_ALIGNMENT.
        let mut buffer_array: [u8; 16] =
            [0x48, 0x65, 0x6C, 0x6C, 0x6F, 0x2C, 0x20, 0x57, 0x6F, 0x72, 0x6C, 0x64, 0x21, 0xcc, 0xcc, 0xcc];
        // "JavaScript" in ASCII.
        let mut unwinding_info_array: [u8; 10] = [0x4A, 0x61, 0x76, 0x61, 0x53, 0x63, 0x72, 0x69, 0x70, 0x74];
        let buffer = &raw mut buffer_array[0];
        let buffer_size = size_of::<[u8; 16]>() as i32;
        let unwinding_info = &raw mut unwinding_info_array[0];
        let unwinding_info_size = size_of::<[u8; 10]>() as i32;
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
        code_desc.origin = std::ptr::null_mut::<Assembler>();
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw const code_desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        check!(Code::has_unwinding_info(code.arrow().arrow().arrow()), c"code->has_unwinding_info()");
        check_eq!(
            Code::body_size(code.arrow().arrow().arrow()),
            buffer_size + unwinding_info_size,
            c"code->body_size() == buffer_size + unwinding_info_size"
        );
        check_eq!(
            0,
            rt::memcmp(
                Code::instruction_start(code.arrow().arrow().arrow()) as *mut rt::c_void,
                buffer as *const rt::c_void,
                buffer_size as usize
            ),
            c"0 == memcmp(reinterpret_cast<void*>(code->instruction_start()), buffer, buffer_size)"
        );
        check_eq!(
            Code::unwinding_info_size(code.arrow().arrow().arrow()),
            unwinding_info_size,
            c"code->unwinding_info_size() == unwinding_info_size"
        );
        check_eq!(
            rt::memcmp(
                Code::unwinding_info_start(code.arrow().arrow().arrow()) as *mut rt::c_void,
                unwinding_info as *const rt::c_void,
                unwinding_info_size as usize
            ),
            0,
            c"memcmp(reinterpret_cast<void*>(code->unwinding_info_start()), unwinding_info, unwinding_info_size) == 0"
        );
        check_eq!(Code::unwinding_info_end(code.arrow().arrow().arrow()).wrapping_sub(Code::instruction_start(code.arrow().arrow().arrow())) as i32, buffer_size + unwinding_info_size, c"static_cast<int>(code->unwinding_info_end() - code->instruction_start()) == buffer_size + unwinding_info_size");
    }
}

pub static CODE_LAYOUT_TEST_CODE_LAYOUT_WITH_UNWINDING_INFO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_code_layout_test_code_layout_with_unwinding_info_test_test_info() {
    *CODE_LAYOUT_TEST_CODE_LAYOUT_WITH_UNWINDING_INFO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCodeLayoutTestCodeLayoutWithUnwindingInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CodeLayoutTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CodeLayoutWithUnwindingInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                65,
            ),
            UniquePtrCodeLayoutTestCodeLayoutWithUnwindingInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CodeLayoutTestCodeLayoutWithUnwindingInfoTest>>(TestFactoryImplVtable::<CodeLayoutTestCodeLayoutWithUnwindingInfoTest>::new_code_layout_test_code_layout_with_unwinding_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeLayoutTestCodeLayoutWithUnwindingInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const CODE_LAYOUT_TEST_CODE_LAYOUT_WITH_UNWINDING_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: CodeLayoutTestCodeLayoutWithUnwindingInfoTestVtable {
        destroy: CodeLayoutTestCodeLayoutWithUnwindingInfoTest::destroy,
        delete: |p0| unsafe {
            CodeLayoutTestCodeLayoutWithUnwindingInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CodeLayoutTestCodeLayoutWithUnwindingInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
