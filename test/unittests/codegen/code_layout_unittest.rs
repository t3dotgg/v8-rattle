// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/code-layout-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_5c06_b5c06, __Cr_unique_ptr_8c9c_a8c9c, make_unique_T_712};
use crate::lib::string::string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::test_utils::{WithContextMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test_vtable {
    pub destroy: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test),
    pub delete: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test),
    pub SetUp: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test),
    pub TearDown: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test),
    pub TestBody: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test),
    pub Setup:
        unsafe fn(*mut CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test_VTABLE: rt::Const<(
    rt::VTable<CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test_vtable {
        destroy: CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test::dtor,
        delete: |p0| unsafe {
            CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        // "Hello, World!" in ASCII, padded to kCodeAlignment.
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
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(
                t_1,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const code_desc,
                code_kind::FOR_TESTING,
            );
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
        };
        rt::check!(
            !Code::has_unwinding_info(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!code->has_unwinding_info()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Code::instruction_size(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            buffer_size,
        );
        rt::check!(_cmp, V8_Fatal, c"code->instruction_size() == buffer_size");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                Code::instruction_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut rt::c_void,
                buffer as *const rt::c_void,
                buffer_size as usize,
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"0 == memcmp(reinterpret_cast<void*>(code->instruction_start()), buffer, buffer_size)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Code::instruction_end(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .wrapping_sub(Code::instruction_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                as i32,
            buffer_size,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"static_cast<int>(code->instruction_end() - code->instruction_start()) == buffer_size"
        );
    }
}

pub static CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test_test_info_() {
    *CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5c06_b5c06);
        string::ctor_0(t_1.p(), c"CodeLayoutTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeLayoutWithoutUnwindingInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                17,
            ),
            __Cr_unique_ptr_5c06_b5c06::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test>>(
                    TestFactoryImpl::<CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test>::internal_new_1ce5c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeLayoutTest_CodeLayoutWithoutUnwindingInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test_vtable {
    pub destroy: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test),
    pub delete: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test),
    pub SetUp: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test),
    pub TearDown: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test),
    pub TestBody: unsafe fn(*mut CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test),
    pub Setup:
        unsafe fn(*mut CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test_VTABLE: rt::Const<(
    rt::VTable<CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test_vtable {
        destroy: CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test::dtor,
        delete: |p0| unsafe {
            CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        // "Hello, World!" in ASCII, padded to kCodeAlignment.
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
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(
                t_1,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw const code_desc,
                code_kind::FOR_TESTING,
            );
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
        };
        rt::check!(
            Code::has_unwinding_info(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"code->has_unwinding_info()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Code::body_size(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            buffer_size.wrapping_add(unwinding_info_size),
        );
        rt::check!(_cmp, V8_Fatal, c"code->body_size() == buffer_size + unwinding_info_size");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                Code::instruction_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut rt::c_void,
                buffer as *const rt::c_void,
                buffer_size as usize,
            ),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"0 == memcmp(reinterpret_cast<void*>(code->instruction_start()), buffer, buffer_size)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Code::unwinding_info_size(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            unwinding_info_size,
        );
        rt::check!(_cmp, V8_Fatal, c"code->unwinding_info_size() == unwinding_info_size");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            rt::memcmp(
                Code::unwinding_info_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    as *mut rt::c_void,
                unwinding_info as *const rt::c_void,
                unwinding_info_size as usize,
            ),
            0,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"memcmp(reinterpret_cast<void*>(code->unwinding_info_start()), unwinding_info, unwinding_info_size) == 0"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Code::unwinding_info_end(code.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .wrapping_sub(Code::instruction_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
                as i32,
            buffer_size.wrapping_add(unwinding_info_size),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(code->unwinding_info_end() - code->instruction_start()) == buffer_size + unwinding_info_size");
    }
}

pub static CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test_test_info_() {
    *CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8c9c_a8c9c);
        string::ctor_0(t_1.p(), c"CodeLayoutTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CodeLayoutWithUnwindingInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/code-layout-unittest.cc".as_ptr(),
                65,
            ),
            __Cr_unique_ptr_8c9c_a8c9c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test>>(
                    TestFactoryImpl::<CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test>::internal_new_d91d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CodeLayoutTest_CodeLayoutWithUnwindingInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
