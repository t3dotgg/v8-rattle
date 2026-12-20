// Copyright 2011 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/parser/func-name-inference-unittest.cc

use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::new_string_type;
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_760d_8760d, __Cr_unique_ptr_7c15_b7c15, __Cr_unique_ptr_d247_fd247, __Cr_unique_ptr_dc35_9dc35,
    __Cr_unique_ptr_fa69_afa69, make_unique_T_712, unique_ptr_07ec, unique_ptr_0a9d, unique_ptr_0da5, unique_ptr_1622,
    unique_ptr_1dda, unique_ptr_1ee4, unique_ptr_20b2, unique_ptr_2113, unique_ptr_2c29, unique_ptr_36ad,
    unique_ptr_4d1d, unique_ptr_5486, unique_ptr_5afc, unique_ptr_6073, unique_ptr_6d62, unique_ptr_79b9,
    unique_ptr_8e68, unique_ptr_93c7, unique_ptr_9e32, unique_ptr_ab1f, unique_ptr_b605, unique_ptr_e3d6,
    unique_ptr_e44a, unique_ptr_fe5f,
};
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::OneByteVector;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::heap_object::{IsSharedFunctionInfo, IsString_Tagged_HeapObject};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String_, String__FlatContent};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::strings::string_search::SearchString_u8_u8;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_FuncNameInferenceTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{CmpHelperSTREQ, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTest),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_VTABLE: rt::Const<(rt::VTable<FuncNameInferenceTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FuncNameInferenceTest_vtable {
            destroy: FuncNameInferenceTest::dtor,
            delete: |p0| unsafe {
                FuncNameInferenceTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FuncNameInferenceTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const FuncNameInferenceTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn CheckFunctionName(
        this: *mut Self,
        script: Local<Script>,
        func_pos_src: *const i8,
        ref_inferred_name: *const i8,
    ) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        // Get script source.
        let obj = DirectHandle::<Object>::new_T_669::<JSFunction>(Utils::v8_OpenDirectHandle_Script_ptr_bool_c5fad(
            Local::<Script>::op_deref(&raw const script),
            false,
        ));
        let shared_function = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            if IsSharedFunctionInfo(obj.internal_op_deref_const_1a7e3()) {
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    obj.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
            } else {
                JSFunction::shared(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        obj.internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
            },
            isolate,
        );
        let i_script = Handle::<crate::src::objects::script::Script>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<crate::src::objects::script::Script>(
                SharedFunctionInfo::script(shared_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        rt::check!(
            IsString_Tagged_HeapObject(
                crate::src::objects::script::Script::source(i_script.internal_op_arrow_const_e867b().op_arrow()).base
            ),
            V8_Fatal,
            c"IsString(i_script->source())"
        );
        let script_src = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                crate::src::objects::script::Script::source(i_script.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        // Find the position of a given func source substring in the source.
        let func_pos: i32 = {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let func_pos_str = OneByteVector(func_pos_src);
            let mut script_content = rt::room!(String__FlatContent);
            String_::GetFlatContent(
                &raw mut script_content,
                script_src.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                &raw const no_gc,
            );
            SearchString_u8_u8(
                isolate,
                String__FlatContent::ToOneByteVector(&raw const script_content),
                func_pos_str,
                0,
            )
        };
        let _cmp = CmpNEImpl_i32_i32(0, func_pos);
        rt::check!(_cmp, V8_Fatal, c"0 != func_pos");
        // Obtain SharedFunctionInfo for the function.
        let shared_func_info =
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                SharedFunctionInfo,
            >(
                Debug::FindInnermostContainingFunctionInfo(Isolate::debug(isolate), i_script, func_pos),
                SourceLocation::CurrentIfDebug(),
            ));
        // Verify inferred function name.
        let mut inferred_name = String_::ToCString(
            SharedFunctionInfo::inferred_name(shared_func_info.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .op_arrow(),
            std::ptr::null_mut::<usize>(),
        );
        let _inferred_name = rt::guard(&raw mut inferred_name);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"ref_inferred_name".as_ptr(),
                c"inferred_name.get()".as_ptr(),
                ref_inferred_name,
                inferred_name.get(),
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
                        c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn Compile(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        src: *const i8,
    ) -> Local<Script> {
        MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            WithContextMixin::<TestWithIsolate>::v8_context::<WithDefaultPlatformMixin<Test>>(
                this as *const WithContextMixin<TestWithIsolate>,
            ),
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(isolate, src, new_string_type::kNormal, -1),
            ),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_GlobalProperty_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_GlobalProperty_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_GlobalProperty_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_GlobalProperty_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_GlobalProperty_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_GlobalProperty_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_GlobalProperty_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_GlobalProperty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_GlobalProperty_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_GlobalProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_GlobalProperty_Test_vtable {
        destroy: FuncNameInferenceTest_GlobalProperty_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_GlobalProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_GlobalProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_GlobalProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_GlobalProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"fun1 = function() { return 1; }\nfun2 = function() { return 2; }\n".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"fun2".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_GlobalProperty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_GlobalProperty_Test_test_info_() {
    *FuncNameInferenceTest_GlobalProperty_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_760d_8760d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GlobalProperty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        88,
                    );
                    t_2.live()
                },
                GetTypeId_FuncNameInferenceTest(),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    88,
                ),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    88,
                ),
                __Cr_unique_ptr_760d_8760d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_GlobalProperty_Test>>(
                        TestFactoryImpl::<FuncNameInferenceTest_GlobalProperty_Test>::internal_new_30ea1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FuncNameInferenceTest_GlobalProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_GlobalVar_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_GlobalVar_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_GlobalVar_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_GlobalVar_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_GlobalVar_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_GlobalVar_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_GlobalVar_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_GlobalVar_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_GlobalVar_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_GlobalVar_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_GlobalVar_Test_vtable {
        destroy: FuncNameInferenceTest_GlobalVar_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_GlobalVar_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_GlobalVar_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_GlobalVar_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_GlobalVar_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"var fun1 = function() { return 1; }\nvar fun2 = function() { return 2; }\n".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"fun2".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_GlobalVar_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_GlobalVar_Test_test_info_() {
    *FuncNameInferenceTest_GlobalVar_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e44a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalVar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_e44a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_GlobalVar_Test>>(TestFactoryImpl::<
                        FuncNameInferenceTest_GlobalVar_Test,
                    >::internal_new_6ee14(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_GlobalVar_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_LocalVar_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_LocalVar_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_LocalVar_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_LocalVar_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_LocalVar_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_LocalVar_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_LocalVar_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_LocalVar_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_LocalVar_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_LocalVar_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_LocalVar_Test_vtable {
        destroy: FuncNameInferenceTest_LocalVar_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_LocalVar_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_LocalVar_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_LocalVar_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_LocalVar_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"function outer() {\n  var fun1 = function() { return 1; }\n  var fun2 = function() { return 2; }\n}"
                .as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"fun2".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_LocalVar_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_LocalVar_Test_test_info_() {
    *FuncNameInferenceTest_LocalVar_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fe5f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LocalVar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_fe5f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_LocalVar_Test>>(TestFactoryImpl::<
                        FuncNameInferenceTest_LocalVar_Test,
                    >::internal_new_7d13b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_LocalVar_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_ObjectProperty_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_ObjectProperty_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_ObjectProperty_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_ObjectProperty_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_ObjectProperty_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_ObjectProperty_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_ObjectProperty_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_ObjectProperty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_ObjectProperty_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_ObjectProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_ObjectProperty_Test_vtable {
        destroy: FuncNameInferenceTest_ObjectProperty_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_ObjectProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_ObjectProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_ObjectProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_ObjectProperty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"var obj = {\n  fun1: function() { return 1; },\n  fun2: class { constructor() { return 2; } }\n}"
                .as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.fun1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"obj.fun2".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_ObjectProperty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_ObjectProperty_Test_test_info_() {
    *FuncNameInferenceTest_ObjectProperty_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1ee4);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ObjectProperty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        122,
                    );
                    t_2.live()
                },
                GetTypeId_FuncNameInferenceTest(),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    122,
                ),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    122,
                ),
                unique_ptr_1ee4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_ObjectProperty_Test>>(
                        TestFactoryImpl::<FuncNameInferenceTest_ObjectProperty_Test>::internal_new_e1f3e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FuncNameInferenceTest_ObjectProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_InConstructor_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_InConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_InConstructor_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_InConstructor_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_InConstructor_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_InConstructor_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_InConstructor_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_InConstructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_InConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_InConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_InConstructor_Test_vtable {
        destroy: FuncNameInferenceTest_InConstructor_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_InConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_InConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_InConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_InConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function MyClass() {\n  this.method1 = function() { return 1; }\n  this.method2 = function() { return 2; }\n}".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.method2".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_InConstructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_InConstructor_Test_test_info_() {
    *FuncNameInferenceTest_InConstructor_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_dc35_9dc35);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InConstructor".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        135,
                    );
                    t_2.live()
                },
                GetTypeId_FuncNameInferenceTest(),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    135,
                ),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    135,
                ),
                __Cr_unique_ptr_dc35_9dc35::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_InConstructor_Test>>(
                        TestFactoryImpl::<FuncNameInferenceTest_InConstructor_Test>::internal_new_8b099(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FuncNameInferenceTest_InConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_Factory_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_Factory_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_Factory_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_Factory_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_Factory_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_Factory_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_Factory_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_Factory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_Factory_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_Factory_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_Factory_Test_vtable {
        destroy: FuncNameInferenceTest_Factory_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_Factory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_Factory_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_Factory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_Factory_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function createMyObj() {\n  var obj = {};\n  obj.method1 = function() { return 1; }\n  obj.method2 = function() { return 2; }\n  return obj;\n}".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.method1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"obj.method2".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_Factory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_Factory_Test_test_info_() {
    *FuncNameInferenceTest_Factory_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a9d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Factory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                148,
            ),
            unique_ptr_0a9d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_Factory_Test>>(TestFactoryImpl::<
                    FuncNameInferenceTest_Factory_Test,
                >::internal_new_96628(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_Factory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_Static_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_Static_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_Static_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_Static_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_Static_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_Static_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_Static_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_Static_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_Static_Test_VTABLE: rt::Const<
    (rt::VTable<FuncNameInferenceTest_Static_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_Static_Test_vtable {
        destroy: FuncNameInferenceTest_Static_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_Static_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_Static_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_Static_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_Static_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function MyClass() {}\nMyClass.static1 = function() { return 1; }\nMyClass.static2 = function() { return 2; }\nMyClass.MyInnerClass = {}\nMyClass.MyInnerClass.static3 = function() { return 3; }\nMyClass.MyInnerClass.static4 = function() { return 4; }".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.static1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.static2".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            c"MyClass.MyInnerClass.static3".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 4".as_ptr(),
            c"MyClass.MyInnerClass.static4".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_Static_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_Static_Test_test_info_() {
    *FuncNameInferenceTest_Static_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6073);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Static".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_6073::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_Static_Test>>(TestFactoryImpl::<
                    FuncNameInferenceTest_Static_Test,
                >::internal_new_6b58c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_Static_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_Prototype_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_Prototype_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_Prototype_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_Prototype_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_Prototype_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_Prototype_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_Prototype_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_Prototype_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_Prototype_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_Prototype_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_Prototype_Test_vtable {
        destroy: FuncNameInferenceTest_Prototype_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_Prototype_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_Prototype_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_Prototype_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_Prototype_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function MyClass() {}\nMyClass.prototype.method1 = function() { return 1; }\nMyClass.prototype.method2 = function() { return 2; }\nMyClass.MyInnerClass = function() {}\nMyClass.MyInnerClass.prototype.method3 = function() { return 3; }\nMyClass.MyInnerClass.prototype.method4 = function() { return 4; }".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.method2".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            c"MyClass.MyInnerClass.method3".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 4".as_ptr(),
            c"MyClass.MyInnerClass.method4".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_Prototype_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_Prototype_Test_test_info_() {
    *FuncNameInferenceTest_Prototype_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1622);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Prototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                180,
            ),
            unique_ptr_1622::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_Prototype_Test>>(TestFactoryImpl::<
                        FuncNameInferenceTest_Prototype_Test,
                    >::internal_new_c3244(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_Prototype_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_ObjectLiteral_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_ObjectLiteral_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_ObjectLiteral_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_ObjectLiteral_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_ObjectLiteral_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_ObjectLiteral_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_ObjectLiteral_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_ObjectLiteral_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_ObjectLiteral_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_ObjectLiteral_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_ObjectLiteral_Test_vtable {
        destroy: FuncNameInferenceTest_ObjectLiteral_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_ObjectLiteral_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_ObjectLiteral_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_ObjectLiteral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_ObjectLiteral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function MyClass() {}\nMyClass.prototype = {\n  method1: function() { return 1; },\n  method2: function() { return 2; } }".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.method2".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_ObjectLiteral_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_ObjectLiteral_Test_test_info_() {
    *FuncNameInferenceTest_ObjectLiteral_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_20b2);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ObjectLiteral".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        197,
                    );
                    t_2.live()
                },
                GetTypeId_FuncNameInferenceTest(),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    197,
                ),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    197,
                ),
                unique_ptr_20b2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_ObjectLiteral_Test>>(
                        TestFactoryImpl::<FuncNameInferenceTest_ObjectLiteral_Test>::internal_new_4464d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FuncNameInferenceTest_ObjectLiteral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_UpperCaseClass_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_UpperCaseClass_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_UpperCaseClass_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_UpperCaseClass_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_UpperCaseClass_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_UpperCaseClass_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_UpperCaseClass_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_UpperCaseClass_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_UpperCaseClass_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_UpperCaseClass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_UpperCaseClass_Test_vtable {
        destroy: FuncNameInferenceTest_UpperCaseClass_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_UpperCaseClass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_UpperCaseClass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_UpperCaseClass_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_UpperCaseClass_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"'use strict';\nclass MyClass {\n  constructor() {\n    this.value = 1;\n  }\n  method() {\n    this.value = 2;\n  }\n}".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"this.value = 1".as_ptr(),
            c"MyClass".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"this.value = 2".as_ptr(),
            c"MyClass.method".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_UpperCaseClass_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_UpperCaseClass_Test_test_info_() {
    *FuncNameInferenceTest_UpperCaseClass_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6d62);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"UpperCaseClass".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        210,
                    );
                    t_2.live()
                },
                GetTypeId_FuncNameInferenceTest(),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    210,
                ),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    210,
                ),
                unique_ptr_6d62::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_UpperCaseClass_Test>>(
                        TestFactoryImpl::<FuncNameInferenceTest_UpperCaseClass_Test>::internal_new_92882(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FuncNameInferenceTest_UpperCaseClass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_LowerCaseClass_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_LowerCaseClass_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_LowerCaseClass_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_LowerCaseClass_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_LowerCaseClass_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_LowerCaseClass_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_LowerCaseClass_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_LowerCaseClass_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_LowerCaseClass_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_LowerCaseClass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_LowerCaseClass_Test_vtable {
        destroy: FuncNameInferenceTest_LowerCaseClass_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_LowerCaseClass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_LowerCaseClass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_LowerCaseClass_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_LowerCaseClass_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"'use strict';\nclass myclass {\n  constructor() {\n    this.value = 1;\n  }\n  method() {\n    this.value = 2;\n  }\n}".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"this.value = 1".as_ptr(),
            c"myclass".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"this.value = 2".as_ptr(),
            c"myclass.method".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_LowerCaseClass_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_LowerCaseClass_Test_test_info_() {
    *FuncNameInferenceTest_LowerCaseClass_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_7c15_b7c15);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LowerCaseClass".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        227,
                    );
                    t_2.live()
                },
                GetTypeId_FuncNameInferenceTest(),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    227,
                ),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    227,
                ),
                __Cr_unique_ptr_7c15_b7c15::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_LowerCaseClass_Test>>(
                        TestFactoryImpl::<FuncNameInferenceTest_LowerCaseClass_Test>::internal_new_630c9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FuncNameInferenceTest_LowerCaseClass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AsParameter_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AsParameter_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_AsParameter_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_AsParameter_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_AsParameter_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_AsParameter_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_AsParameter_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_AsParameter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_AsParameter_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_AsParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_AsParameter_Test_vtable {
        destroy: FuncNameInferenceTest_AsParameter_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_AsParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_AsParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_AsParameter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_AsParameter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function f1(a) { return a(); }\nfunction f2(a, b) { return a() + b(); }\nvar result1 = f1(function() { return 1; })\nvar result2 = f2(function() { return 2; }, function() { return 3; })".as_ptr());
        // Can't infer names here.
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_AsParameter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_AsParameter_Test_test_info_() {
    *FuncNameInferenceTest_AsParameter_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_79b9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AsParameter".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        244,
                    );
                    t_2.live()
                },
                GetTypeId_FuncNameInferenceTest(),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    244,
                ),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    244,
                ),
                unique_ptr_79b9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_AsParameter_Test>>(
                        TestFactoryImpl::<FuncNameInferenceTest_AsParameter_Test>::internal_new_68885(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FuncNameInferenceTest_AsParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_MultipleFuncsConditional_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_MultipleFuncsConditional_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsConditional_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsConditional_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsConditional_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsConditional_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsConditional_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsConditional_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_MultipleFuncsConditional_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_MultipleFuncsConditional_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_MultipleFuncsConditional_Test_vtable {
        destroy: FuncNameInferenceTest_MultipleFuncsConditional_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_MultipleFuncsConditional_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_MultipleFuncsConditional_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_MultipleFuncsConditional_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_MultipleFuncsConditional_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"var x = 0;\nfun1 = x ?\n    function() { return 1; } :\n    function() { return 2; }".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"fun1".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_MultipleFuncsConditional_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_MultipleFuncsConditional_Test_test_info_() {
    *FuncNameInferenceTest_MultipleFuncsConditional_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fa69_afa69);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleFuncsConditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                259,
            ),
            __Cr_unique_ptr_fa69_afa69::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_MultipleFuncsConditional_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_MultipleFuncsConditional_Test>::internal_new_fe8ec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_MultipleFuncsConditional_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_MultipleFuncsInLiteral_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_MultipleFuncsInLiteral_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsInLiteral_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsInLiteral_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsInLiteral_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsInLiteral_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsInLiteral_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_MultipleFuncsInLiteral_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_MultipleFuncsInLiteral_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_MultipleFuncsInLiteral_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_MultipleFuncsInLiteral_Test_vtable {
        destroy: FuncNameInferenceTest_MultipleFuncsInLiteral_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_MultipleFuncsInLiteral_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_MultipleFuncsInLiteral_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_MultipleFuncsInLiteral_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_MultipleFuncsInLiteral_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"var x = 0;\nfunction MyClass() {}\nMyClass.prototype = {\n  method1: x ? function() { return 1; } :\n               function() { return 2; } }".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_MultipleFuncsInLiteral_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_MultipleFuncsInLiteral_Test_test_info_() {
    *FuncNameInferenceTest_MultipleFuncsInLiteral_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2113);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleFuncsInLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                271,
            ),
            unique_ptr_2113::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_MultipleFuncsInLiteral_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_MultipleFuncsInLiteral_Test>::internal_new_c6141(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_MultipleFuncsInLiteral_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test),
    pub Setup: unsafe fn(
        *mut FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test_vtable {
        destroy: FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"(function() {\n  (function() {\n      var a = 1;\n      return;\n  })();\n  var b = function() {\n      var c = 1;\n      return;\n  };\n})();".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test_test_info_() {
    *FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d1d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AnonymousInAnonymousClosure1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                285,
            ),
            unique_ptr_4d1d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test>::internal_new_e3f59(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_AnonymousInAnonymousClosure1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test),
    pub Setup: unsafe fn(
        *mut FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test_vtable {
        destroy: FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"(function() {\n  (function() {\n      var a = 1;\n      return;\n  })();\n  var c = 1;\n})();".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test_test_info_() {
    *FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0da5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AnonymousInAnonymousClosure2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    302,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                302,
            ),
            unique_ptr_0da5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test>::internal_new_08580(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_AnonymousInAnonymousClosure2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_NamedInAnonymousClosure_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_NamedInAnonymousClosure_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_NamedInAnonymousClosure_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_NamedInAnonymousClosure_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_NamedInAnonymousClosure_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_NamedInAnonymousClosure_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_NamedInAnonymousClosure_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_NamedInAnonymousClosure_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_NamedInAnonymousClosure_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_NamedInAnonymousClosure_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_NamedInAnonymousClosure_Test_vtable {
        destroy: FuncNameInferenceTest_NamedInAnonymousClosure_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_NamedInAnonymousClosure_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_NamedInAnonymousClosure_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_NamedInAnonymousClosure_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_NamedInAnonymousClosure_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"var foo = function() {\n  (function named() {\n      var a = 1;\n  })();\n  var c = 1;\n  return;\n};"
                .as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return".as_ptr(),
            c"foo".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_NamedInAnonymousClosure_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_NamedInAnonymousClosure_Test_test_info_() {
    *FuncNameInferenceTest_NamedInAnonymousClosure_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5486);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NamedInAnonymousClosure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                316,
            ),
            unique_ptr_5486::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_NamedInAnonymousClosure_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_NamedInAnonymousClosure_Test>::internal_new_28367(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_NamedInAnonymousClosure_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

/// See http://code.google.com/p/v8/issues/detail?id=380
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_Issue380_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_Issue380_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_Issue380_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_Issue380_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_Issue380_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_Issue380_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_Issue380_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_Issue380_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_Issue380_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_Issue380_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_Issue380_Test_vtable {
        destroy: FuncNameInferenceTest_Issue380_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_Issue380_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_Issue380_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_Issue380_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_Issue380_Test_VTABLE.0.0.slots as *const rt::Table;
        // See http://code.google.com/p/v8/issues/detail?id=380
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function a() {\nvar result = function(p,a,c,k,e,d){return p}(\"if blah blah\",62,1976,'a|b'.split('|'),0,{})\n}".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return p".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_Issue380_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_Issue380_Test_test_info_() {
    *FuncNameInferenceTest_Issue380_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1dda);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Issue380".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                331,
            ),
            unique_ptr_1dda::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_Issue380_Test>>(TestFactoryImpl::<
                        FuncNameInferenceTest_Issue380_Test,
                    >::internal_new_63220(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_Issue380_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_MultipleAssignments_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_MultipleAssignments_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_MultipleAssignments_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_MultipleAssignments_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_MultipleAssignments_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_MultipleAssignments_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_MultipleAssignments_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_MultipleAssignments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_MultipleAssignments_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_MultipleAssignments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_MultipleAssignments_Test_vtable {
        destroy: FuncNameInferenceTest_MultipleAssignments_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_MultipleAssignments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_MultipleAssignments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_MultipleAssignments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_MultipleAssignments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"var fun1 = fun2 = function () { return 1; }\nvar bar1 = bar2 = bar3 = function () { return 2; }\nfoo1 = foo2 = function () { return 3; }\nbaz1 = baz2 = baz3 = function () { return 4; }".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun2".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"bar3".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            c"foo2".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 4".as_ptr(),
            c"baz3".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_MultipleAssignments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_MultipleAssignments_Test_test_info_() {
    *FuncNameInferenceTest_MultipleAssignments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b605);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultipleAssignments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                343,
            ),
            unique_ptr_b605::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_MultipleAssignments_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_MultipleAssignments_Test>::internal_new_fbb6f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_MultipleAssignments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AsConstructorParameter_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AsConstructorParameter_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_AsConstructorParameter_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_AsConstructorParameter_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_AsConstructorParameter_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_AsConstructorParameter_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_AsConstructorParameter_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_AsConstructorParameter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_AsConstructorParameter_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_AsConstructorParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_AsConstructorParameter_Test_vtable {
        destroy: FuncNameInferenceTest_AsConstructorParameter_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_AsConstructorParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_AsConstructorParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_AsConstructorParameter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_AsConstructorParameter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function Foo() {}\nvar foo = new Foo(function() { return 1; })\nvar bar = new Foo(function() { return 2; }, function() { return 3; })".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_AsConstructorParameter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_AsConstructorParameter_Test_test_info_() {
    *FuncNameInferenceTest_AsConstructorParameter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8e68);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsConstructorParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    358,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                358,
            ),
            unique_ptr_8e68::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_AsConstructorParameter_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_AsConstructorParameter_Test>::internal_new_09fbc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_AsConstructorParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_FactoryHashmap_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_FactoryHashmap_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmap_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmap_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmap_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmap_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmap_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_FactoryHashmap_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_FactoryHashmap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_FactoryHashmap_Test_vtable {
        destroy: FuncNameInferenceTest_FactoryHashmap_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_FactoryHashmap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_FactoryHashmap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_FactoryHashmap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_FactoryHashmap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function createMyObj() {\n  var obj = {};\n  obj[\"method1\"] = function() { return 1; }\n  obj[\"method2\"] = function() { return 2; }\n  return obj;\n}".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.method1".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"obj.method2".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_FactoryHashmap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_FactoryHashmap_Test_test_info_() {
    *FuncNameInferenceTest_FactoryHashmap_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ab1f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FactoryHashmap".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        371,
                    );
                    t_2.live()
                },
                GetTypeId_FuncNameInferenceTest(),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    371,
                ),
                SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                    371,
                ),
                unique_ptr_ab1f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_FactoryHashmap_Test>>(
                        TestFactoryImpl::<FuncNameInferenceTest_FactoryHashmap_Test>::internal_new_4f376(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl FuncNameInferenceTest_FactoryHashmap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_FactoryHashmapVariable_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_FactoryHashmapVariable_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapVariable_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapVariable_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapVariable_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapVariable_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapVariable_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapVariable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_FactoryHashmapVariable_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_FactoryHashmapVariable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_FactoryHashmapVariable_Test_vtable {
        destroy: FuncNameInferenceTest_FactoryHashmapVariable_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_FactoryHashmapVariable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_FactoryHashmapVariable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_FactoryHashmapVariable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_FactoryHashmapVariable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function createMyObj() {\n  var obj = {};\n  var methodName = \"method1\";\n  obj[methodName] = function() { return 1; }\n  methodName = \"method2\";\n  obj[methodName] = function() { return 2; }\n  return obj;\n}".as_ptr());
        // Can't infer function names statically.
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.<computed>".as_ptr(),
        );
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"obj.<computed>".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_FactoryHashmapVariable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_FactoryHashmapVariable_Test_test_info_() {
    *FuncNameInferenceTest_FactoryHashmapVariable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FactoryHashmapVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                386,
            ),
            unique_ptr_07ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_FactoryHashmapVariable_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_FactoryHashmapVariable_Test>::internal_new_b0623(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_FactoryHashmapVariable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_FactoryHashmapConditional_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_FactoryHashmapConditional_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapConditional_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapConditional_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapConditional_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapConditional_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapConditional_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_FactoryHashmapConditional_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_FactoryHashmapConditional_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_FactoryHashmapConditional_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_FactoryHashmapConditional_Test_vtable {
        destroy: FuncNameInferenceTest_FactoryHashmapConditional_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_FactoryHashmapConditional_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_FactoryHashmapConditional_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_FactoryHashmapConditional_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_FactoryHashmapConditional_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"function createMyObj() {\n  var obj = {};\n  obj[0 ? \"method1\" : \"method2\"] = function() { return 1; }\n  return obj;\n}".as_ptr());
        // Can't infer the function name statically.
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.<computed>".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_FactoryHashmapConditional_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_FactoryHashmapConditional_Test_test_info_() {
    *FuncNameInferenceTest_FactoryHashmapConditional_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e32);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FactoryHashmapConditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                404,
            ),
            unique_ptr_9e32::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_FactoryHashmapConditional_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_FactoryHashmapConditional_Test>::internal_new_2f6c5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_FactoryHashmapConditional_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_GlobalAssignmentAndCall_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_GlobalAssignmentAndCall_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_GlobalAssignmentAndCall_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_GlobalAssignmentAndCall_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_GlobalAssignmentAndCall_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_GlobalAssignmentAndCall_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_GlobalAssignmentAndCall_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_GlobalAssignmentAndCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_GlobalAssignmentAndCall_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_GlobalAssignmentAndCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_GlobalAssignmentAndCall_Test_vtable {
        destroy: FuncNameInferenceTest_GlobalAssignmentAndCall_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_GlobalAssignmentAndCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_GlobalAssignmentAndCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_GlobalAssignmentAndCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_GlobalAssignmentAndCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"var Foo = function() {\n  return 1;\n}();\nvar Baz = Bar = function() {\n  return 2;\n}".as_ptr(),
        );
        // The inferred name is empty, because this is an assignment of a result.
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        // See MultipleAssignments test.
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"Bar".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_GlobalAssignmentAndCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_GlobalAssignmentAndCall_Test_test_info_() {
    *FuncNameInferenceTest_GlobalAssignmentAndCall_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e3d6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalAssignmentAndCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    418,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                418,
            ),
            unique_ptr_e3d6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_GlobalAssignmentAndCall_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_GlobalAssignmentAndCall_Test>::internal_new_b6a4d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_GlobalAssignmentAndCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AssignmentAndCall_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_AssignmentAndCall_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_AssignmentAndCall_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_AssignmentAndCall_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_AssignmentAndCall_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_AssignmentAndCall_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_AssignmentAndCall_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_AssignmentAndCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_AssignmentAndCall_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_AssignmentAndCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_AssignmentAndCall_Test_vtable {
        destroy: FuncNameInferenceTest_AssignmentAndCall_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_AssignmentAndCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_AssignmentAndCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_AssignmentAndCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_AssignmentAndCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"(function Enclosing() {\n  var Foo;\n  Foo = function() {\n    return 1;\n  }();\n  var Baz = Bar = function() {\n    return 2;\n  }\n})();".as_ptr());
        // The inferred name is empty, because this is an assignment of a result.
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        // See MultipleAssignments test.
        // TODO(2276): Lazy compiling the enclosing outer closure would yield
        // in "Enclosing.Bar" being the inferred name here.
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"Bar".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_AssignmentAndCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_AssignmentAndCall_Test_test_info_() {
    *FuncNameInferenceTest_AssignmentAndCall_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d247_fd247);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssignmentAndCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    434,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                434,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                434,
            ),
            __Cr_unique_ptr_d247_fd247::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_AssignmentAndCall_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_AssignmentAndCall_Test>::internal_new_5e536(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_AssignmentAndCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test),
    pub Setup: unsafe fn(
        *mut FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test_vtable {
        destroy: FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"(function () {\n    var EventSource = function () { };\n    EventSource.prototype.addListener = function () {\n        return 2012;\n    };\n    this.PublicEventSource = EventSource;\n})();".as_ptr());
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2012".as_ptr(),
            c"EventSource.addListener".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test_test_info_() {
    *FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5afc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MethodAssignmentInAnonymousFunctionCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    455,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                455,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                455,
            ),
            unique_ptr_5afc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test>,
                >(TestFactoryImpl::<
                    FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test,
                >::internal_new_ec516());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_MethodAssignmentInAnonymousFunctionCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_ReturnAnonymousFunction_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_ReturnAnonymousFunction_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_ReturnAnonymousFunction_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_ReturnAnonymousFunction_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_ReturnAnonymousFunction_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_ReturnAnonymousFunction_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_ReturnAnonymousFunction_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_ReturnAnonymousFunction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_ReturnAnonymousFunction_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_ReturnAnonymousFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_ReturnAnonymousFunction_Test_vtable {
        destroy: FuncNameInferenceTest_ReturnAnonymousFunction_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_ReturnAnonymousFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_ReturnAnonymousFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_ReturnAnonymousFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_ReturnAnonymousFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"(function() {\n  function wrapCode() {\n    return function () {\n      return 2012;\n    };\n  };\n  var foo = 10;\n  function f() {\n    return wrapCode();\n  }\n  this.ref = f;\n})()".as_ptr());
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            WithContextMixin::<TestWithIsolate>::v8_context::<WithDefaultPlatformMixin<Test>>(
                this as *const WithContextMixin<TestWithIsolate>,
            ),
        ));
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2012".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_ReturnAnonymousFunction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_ReturnAnonymousFunction_Test_test_info_() {
    *FuncNameInferenceTest_ReturnAnonymousFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnAnonymousFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    470,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                470,
            ),
            unique_ptr_93c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_ReturnAnonymousFunction_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_ReturnAnonymousFunction_Test>::internal_new_487e5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_ReturnAnonymousFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_IgnoreExtendsClause_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_IgnoreExtendsClause_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_IgnoreExtendsClause_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_IgnoreExtendsClause_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_IgnoreExtendsClause_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_IgnoreExtendsClause_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_IgnoreExtendsClause_Test),
    pub Setup:
        unsafe fn(*mut FuncNameInferenceTest_IgnoreExtendsClause_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_IgnoreExtendsClause_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_IgnoreExtendsClause_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_IgnoreExtendsClause_Test_vtable {
        destroy: FuncNameInferenceTest_IgnoreExtendsClause_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_IgnoreExtendsClause_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_IgnoreExtendsClause_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_IgnoreExtendsClause_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_IgnoreExtendsClause_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(this as *mut FuncNameInferenceTest, <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>), c"(function() {\n  var foo = {};\n  foo.C = class {}\n  class D extends foo.C {}\n  foo.bar = function() { return 1; };\n})()".as_ptr());
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            WithContextMixin::<TestWithIsolate>::v8_context::<WithDefaultPlatformMixin<Test>>(
                this as *const WithContextMixin<TestWithIsolate>,
            ),
        ));
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"foo.bar".as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_IgnoreExtendsClause_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_IgnoreExtendsClause_Test_test_info_() {
    *FuncNameInferenceTest_IgnoreExtendsClause_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_36ad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IgnoreExtendsClause".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                490,
            ),
            unique_ptr_36ad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_IgnoreExtendsClause_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_IgnoreExtendsClause_Test>::internal_new_a62c0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_IgnoreExtendsClause_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_ParameterAndArrow_Test {
    pub base: FuncNameInferenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest_ParameterAndArrow_Test_vtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest_ParameterAndArrow_Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTest_ParameterAndArrow_Test),
    pub SetUp: unsafe fn(*mut FuncNameInferenceTest_ParameterAndArrow_Test),
    pub TearDown: unsafe fn(*mut FuncNameInferenceTest_ParameterAndArrow_Test),
    pub TestBody: unsafe fn(*mut FuncNameInferenceTest_ParameterAndArrow_Test),
    pub Setup: unsafe fn(*mut FuncNameInferenceTest_ParameterAndArrow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FuncNameInferenceTest_ParameterAndArrow_Test_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTest_ParameterAndArrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTest_ParameterAndArrow_Test_vtable {
        destroy: FuncNameInferenceTest_ParameterAndArrow_Test::dtor,
        delete: |p0| unsafe {
            FuncNameInferenceTest_ParameterAndArrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FuncNameInferenceTest_ParameterAndArrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FuncNameInferenceTest_ParameterAndArrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FuncNameInferenceTest::ctor(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FuncNameInferenceTest_ParameterAndArrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(<WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
            this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
        )));
        let script = FuncNameInferenceTest::Compile(
            this as *mut FuncNameInferenceTest,
            <WithIsolateMixin<WithDefaultPlatformMixin<Test>>>::v8_isolate(
                this as *const WithIsolateMixin<WithDefaultPlatformMixin<Test>>,
            ),
            c"(function(param) {\n  (() => { return 2017 })();\n})()".as_ptr(),
        );
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            WithContextMixin::<TestWithIsolate>::v8_context::<WithDefaultPlatformMixin<Test>>(
                this as *const WithContextMixin<TestWithIsolate>,
            ),
        ));
        FuncNameInferenceTest::CheckFunctionName(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2017".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FuncNameInferenceTest_ParameterAndArrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FuncNameInferenceTest_ParameterAndArrow_Test_test_info_() {
    *FuncNameInferenceTest_ParameterAndArrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2c29);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParameterAndArrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    505,
                );
                t_2.live()
            },
            GetTypeId_FuncNameInferenceTest(),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                505,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                505,
            ),
            unique_ptr_2c29::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FuncNameInferenceTest_ParameterAndArrow_Test>>(
                    TestFactoryImpl::<FuncNameInferenceTest_ParameterAndArrow_Test>::internal_new_2abae(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTest_ParameterAndArrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FuncNameInferenceTest::dtor(this as *mut FuncNameInferenceTest); }
}
