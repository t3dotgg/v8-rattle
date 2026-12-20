// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/direct-handles-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_internal::{
    WrappedIterator_1dcb, WrappedIterator_4d69, WrappedIterator_7896, WrappedIterator_8bc9, kNullAddress,
};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{Number, String_, new_string_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_6696_f6696, make_unique_T_712, unique_ptr_1d63, unique_ptr_3f39, unique_ptr_615d, unique_ptr_63ed,
    unique_ptr_844f, unique_ptr_8a53, unique_ptr_8d78, unique_ptr_9921, unique_ptr_a1e9, unique_ptr_a36c,
    unique_ptr_e4ae, unique_ptr_ec34, unique_ptr_f041, unique_ptr_f9b7,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::small_vector::base_kInlineSize_ce903;
use crate::src::common::globals::{allocation_type, thread_kind};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleSmallVector_HeapNumber_10, DirectHandleSmallVector_String__10, DirectHandleVector, Handle,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle, MaybeObjectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_3928, make_unique_54d4};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGT_u32_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_8eb79;
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_CreateDirectHandleFromLocal_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_CreateDirectHandleFromLocal_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesTest_CreateDirectHandleFromLocal_Test),
    pub delete: unsafe fn(*mut DirectHandlesTest_CreateDirectHandleFromLocal_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesTest_CreateDirectHandleFromLocal_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesTest_CreateDirectHandleFromLocal_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesTest_CreateDirectHandleFromLocal_Test),
    pub Setup:
        unsafe fn(*mut DirectHandlesTest_CreateDirectHandleFromLocal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesTest_CreateDirectHandleFromLocal_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTest_CreateDirectHandleFromLocal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTest_CreateDirectHandleFromLocal_Test_vtable {
        destroy: DirectHandlesTest_CreateDirectHandleFromLocal_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesTest_CreateDirectHandleFromLocal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesTest_CreateDirectHandleFromLocal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesTest_CreateDirectHandleFromLocal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesTest_CreateDirectHandleFromLocal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let foo = String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        );
        let direct = Utils::OpenDirectHandle_String__ptr(Local::<String_>::op_deref(&raw const foo), false);
        let handle = Utils::OpenIndirectHandle_String__ptr(Local::<String_>::op_deref(&raw const foo), false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<
                crate::src::objects::string::String_,
                crate::src::objects::string::String_,
            >(
                &raw mut gtest_ar,
                c"*direct".as_ptr(),
                c"*handle".as_ptr(),
                &direct.internal_op_deref_const_6bcd5(),
                &handle.internal_op_deref_const_a21ff(),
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DirectHandlesTest_CreateDirectHandleFromLocal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandlesTest_CreateDirectHandleFromLocal_Test_test_info_() {
    *DirectHandlesTest_CreateDirectHandleFromLocal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_844f);
        string::ctor_0(t_1.p(), c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CreateDirectHandleFromLocal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 19);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 19), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 19), unique_ptr_844f::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesTest_CreateDirectHandleFromLocal_Test>>(TestFactoryImpl::<DirectHandlesTest_CreateDirectHandleFromLocal_Test>::internal_new_9b430());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTest_CreateDirectHandleFromLocal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_HandleNull_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_HandleNull_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesTest_HandleNull_Test),
    pub delete: unsafe fn(*mut DirectHandlesTest_HandleNull_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesTest_HandleNull_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesTest_HandleNull_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesTest_HandleNull_Test),
    pub Setup: unsafe fn(*mut DirectHandlesTest_HandleNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesTest_HandleNull_Test_VTABLE: rt::Const<
    (rt::VTable<DirectHandlesTest_HandleNull_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTest_HandleNull_Test_vtable {
        destroy: DirectHandlesTest_HandleNull_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesTest_HandleNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesTest_HandleNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesTest_HandleNull_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesTest_HandleNull_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let n = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_usize(kNullAddress),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(n.is_null()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        33,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"n.is_null()".as_ptr(),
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
    }
}

pub static DirectHandlesTest_HandleNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandlesTest_HandleNull_Test_test_info_() {
    *DirectHandlesTest_HandleNull_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f041);
        string::ctor_0(t_1.p(), c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"HandleNull".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 29);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 29), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 29), unique_ptr_f041::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesTest_HandleNull_Test>>(TestFactoryImpl::<DirectHandlesTest_HandleNull_Test>::internal_new_90ad0());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTest_HandleNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_CreateLocalFromDirectHandle_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_CreateLocalFromDirectHandle_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesTest_CreateLocalFromDirectHandle_Test),
    pub delete: unsafe fn(*mut DirectHandlesTest_CreateLocalFromDirectHandle_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesTest_CreateLocalFromDirectHandle_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesTest_CreateLocalFromDirectHandle_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesTest_CreateLocalFromDirectHandle_Test),
    pub Setup:
        unsafe fn(*mut DirectHandlesTest_CreateLocalFromDirectHandle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesTest_CreateLocalFromDirectHandle_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTest_CreateLocalFromDirectHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTest_CreateLocalFromDirectHandle_Test_vtable {
        destroy: DirectHandlesTest_CreateLocalFromDirectHandle_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesTest_CreateLocalFromDirectHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesTest_CreateLocalFromDirectHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesTest_CreateLocalFromDirectHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesTest_CreateLocalFromDirectHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let handle = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        );
        let direct = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(handle);
        let l1 = Utils::ToLocal_DirectHandle_String_(direct);
        let l2 = Utils::ToLocal_Handle_String_(handle);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<String_, String_>(
                &raw mut gtest_ar,
                c"l1".as_ptr(),
                c"l2".as_ptr(),
                &raw const l1,
                &raw const l2,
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DirectHandlesTest_CreateLocalFromDirectHandle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandlesTest_CreateLocalFromDirectHandle_Test_test_info_() {
    *DirectHandlesTest_CreateLocalFromDirectHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f39);
        string::ctor_0(t_1.p(), c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CreateLocalFromDirectHandle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 36);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 36), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 36), unique_ptr_3f39::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesTest_CreateLocalFromDirectHandle_Test>>(TestFactoryImpl::<DirectHandlesTest_CreateLocalFromDirectHandle_Test>::internal_new_3779e());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTest_CreateLocalFromDirectHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_CreateMaybeDirectHandle_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_CreateMaybeDirectHandle_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectHandle_Test),
    pub delete: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectHandle_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectHandle_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectHandle_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectHandle_Test),
    pub Setup:
        unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectHandle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesTest_CreateMaybeDirectHandle_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTest_CreateMaybeDirectHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTest_CreateMaybeDirectHandle_Test_vtable {
        destroy: DirectHandlesTest_CreateMaybeDirectHandle_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesTest_CreateMaybeDirectHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesTest_CreateMaybeDirectHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesTest_CreateMaybeDirectHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesTest_CreateMaybeDirectHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let handle = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        );
        let direct = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(handle);
        let maybe_direct = MaybeDirectHandle::<crate::src::objects::string::String_>::new_T_259::<
            crate::src::objects::string::String_,
        >(direct);
        let maybe_handle = MaybeHandle::<crate::src::objects::string::String_>::new_T_39::<
            crate::src::objects::string::String_,
        >(handle);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb::<
                crate::src::objects::string::String_,
                crate::src::objects::string::String_,
            >(
                &raw mut gtest_ar,
                c"*maybe_direct.ToHandleChecked()".as_ptr(),
                c"*maybe_handle.ToHandleChecked()".as_ptr(),
                &maybe_direct.ToHandleChecked().internal_op_deref_const_6bcd5(),
                &maybe_handle.ToHandleChecked().internal_op_deref_const_a21ff(),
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DirectHandlesTest_CreateMaybeDirectHandle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandlesTest_CreateMaybeDirectHandle_Test_test_info_() {
    *DirectHandlesTest_CreateMaybeDirectHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a53);
        string::ctor_0(t_1.p(), c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CreateMaybeDirectHandle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 48);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 48), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 48), unique_ptr_8a53::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesTest_CreateMaybeDirectHandle_Test>>(TestFactoryImpl::<DirectHandlesTest_CreateMaybeDirectHandle_Test>::internal_new_9bddc());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTest_CreateMaybeDirectHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_CreateMaybeDirectObjectHandle_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_CreateMaybeDirectObjectHandle_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectObjectHandle_Test),
    pub delete: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectObjectHandle_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectObjectHandle_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectObjectHandle_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectObjectHandle_Test),
    pub Setup:
        unsafe fn(*mut DirectHandlesTest_CreateMaybeDirectObjectHandle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesTest_CreateMaybeDirectObjectHandle_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTest_CreateMaybeDirectObjectHandle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTest_CreateMaybeDirectObjectHandle_Test_vtable {
        destroy: DirectHandlesTest_CreateMaybeDirectObjectHandle_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesTest_CreateMaybeDirectObjectHandle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesTest_CreateMaybeDirectObjectHandle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesTest_CreateMaybeDirectObjectHandle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesTest_CreateMaybeDirectObjectHandle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let handle = FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )) as *mut FactoryBase<Factory>,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        );
        let direct = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(handle);
        let maybe_direct = MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<
            crate::src::objects::string::String_,
        >(direct));
        let maybe_handle = MaybeObjectHandle::new_Handle_Object(Handle::<Object>::new_T_172::<
            crate::src::objects::string::String_,
        >(handle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_59ad(
                &raw mut gtest_ar,
                c"*maybe_direct".as_ptr(),
                c"*maybe_handle".as_ptr(),
                &maybe_direct.op_deref(),
                &maybe_handle.op_deref(),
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
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DirectHandlesTest_CreateMaybeDirectObjectHandle_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DirectHandlesTest_CreateMaybeDirectObjectHandle_Test_test_info_() {
    *DirectHandlesTest_CreateMaybeDirectObjectHandle_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e4ae);
        string::ctor_0(t_1.p(), c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"CreateMaybeDirectObjectHandle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 60);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 60), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 60), unique_ptr_e4ae::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesTest_CreateMaybeDirectObjectHandle_Test>>(TestFactoryImpl::<DirectHandlesTest_CreateMaybeDirectObjectHandle_Test>::internal_new_150b0());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTest_CreateMaybeDirectObjectHandle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_IsIdenticalTo_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_IsIdenticalTo_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesTest_IsIdenticalTo_Test),
    pub delete: unsafe fn(*mut DirectHandlesTest_IsIdenticalTo_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesTest_IsIdenticalTo_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesTest_IsIdenticalTo_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesTest_IsIdenticalTo_Test),
    pub Setup: unsafe fn(*mut DirectHandlesTest_IsIdenticalTo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesTest_IsIdenticalTo_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTest_IsIdenticalTo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTest_IsIdenticalTo_Test_vtable {
        destroy: DirectHandlesTest_IsIdenticalTo_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesTest_IsIdenticalTo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesTest_IsIdenticalTo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesTest_IsIdenticalTo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesTest_IsIdenticalTo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let d1 = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let d2 = d1;
        let d3 = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) as *mut FactoryBase<Factory>,
                c"bar".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let d4 = DirectHandle::<crate::src::objects::string::String_>::new();
        let d5 = DirectHandle::<crate::src::objects::string::String_>::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    d1.is_identical_to_711::<crate::src::objects::string::String_>(d2),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d2)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    d2.is_identical_to_711::<crate::src::objects::string::String_>(d1),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        83,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d2.is_identical_to(d1)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    d1.is_identical_to_711::<crate::src::objects::string::String_>(d3),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d3)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    d1.is_identical_to_711::<crate::src::objects::string::String_>(d4),
                ),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d4)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    d4.is_identical_to_711::<crate::src::objects::string::String_>(d1),
                ),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d4.is_identical_to(d1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    d4.is_identical_to_711::<crate::src::objects::string::String_>(d5),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d4.is_identical_to(d5)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static DirectHandlesTest_IsIdenticalTo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandlesTest_IsIdenticalTo_Test_test_info_() {
    *DirectHandlesTest_IsIdenticalTo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a36c);
        string::ctor_0(t_1.p(), c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"IsIdenticalTo".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 72);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 72), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 72), unique_ptr_a36c::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesTest_IsIdenticalTo_Test>>(TestFactoryImpl::<DirectHandlesTest_IsIdenticalTo_Test>::internal_new_b6f0f());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTest_IsIdenticalTo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test),
    pub delete: unsafe fn(*mut DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test),
    pub Setup: unsafe fn(
        *mut DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test_vtable {
        destroy: DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let foo = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let bar = DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) as *mut FactoryBase<Factory>,
                c"bar".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let d1 = MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<
            crate::src::objects::string::String_,
        >(foo));
        let d2 = MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<
            crate::src::objects::string::String_,
        >(foo));
        let d3 = MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle::<Object>::new_T_669::<
            crate::src::objects::string::String_,
        >(bar));
        let d4 = MaybeObjectDirectHandle::new();
        let d5 = MaybeObjectDirectHandle::new();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(d1.is_identical_to(&raw const d2)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        102,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d2)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(d2.is_identical_to(&raw const d1)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d2.is_identical_to(d1)".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(d1.is_identical_to(&raw const d3)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d3)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(d1.is_identical_to(&raw const d4)),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d1.is_identical_to(d4)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(d4.is_identical_to(&raw const d1)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d4.is_identical_to(d1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(d4.is_identical_to(&raw const d5)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"d4.is_identical_to(d5)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test_test_info_() {
    *DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1d63);
        string::ctor_0(t_1.p(), c"DirectHandlesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"MaybeObjectDirectHandleIsIdenticalTo".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 90);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 90), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 90), unique_ptr_1d63::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test>>(TestFactoryImpl::<DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test>::internal_new_90733());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesTest_MaybeObjectDirectHandleIsIdenticalTo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

pub unsafe fn TestContainerOfDirectHandles_c98f(
    isolate: *mut Isolate,
    container: *mut DirectHandleSmallVector_String__10,
    capacity: i32,
) {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let context = Context::New(
        v8_isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::local!(scope, Context_Scope);
    Context_Scope::ctor(scope, context);
    let _scope = rt::guard(scope);
    for i in 0..capacity {
        rt::local!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        ostream::op_shl_i32(os as *mut ostream, i);
        {
            rt::temp!(t_1, string);
            DirectHandleSmallVector_String__10::push_back(
                container,
                DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        string::__Cr_c_str_const_e0295({
                            ostringstream::str__const(t_1.p(), os);
                            t_1.live()
                        }),
                        allocation_type::kYoung,
                    ),
                ),
            );
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"static_cast<size_t>(capacity)".as_ptr(),
            c"container.size()".as_ptr(),
            &(capacity as usize),
            &DirectHandleSmallVector_String__10::size(container),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                    327,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
    let mut begin_1 = DirectHandleSmallVector_String__10::begin(container);
    let end_1 = DirectHandleSmallVector_String__10::end(container);
    while !begin_1.internal_op_eq_T_const_1692_47631(&raw const end_1) {
        let string = *begin_1.internal_op_deref_const_421d1();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(string.is_null()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string.is_null()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        WrappedIterator_1dcb::internal_op_inc_2ec0d(&raw mut begin_1);
    }
    let mut i: i32 = 0;
    while i < capacity {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_u32_u32(
                &raw mut gtest_ar,
                c"container[i]->length()".as_ptr(),
                c"0u".as_ptr(),
                &crate::src::objects::string::String_::length(
                    (*DirectHandleSmallVector_String__10::op_index(container, i as usize))
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                ),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_u32_u32(
                &raw mut gtest_ar,
                c"(*container[i])->length()".as_ptr(),
                c"0u".as_ptr(),
                &crate::src::objects::string::String_::length(
                    (*DirectHandleSmallVector_String__10::op_index(container, i as usize))
                        .internal_op_deref_const_6bcd5()
                        .op_arrow(),
                ),
                &0,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        let string =
            Utils::ToLocal_DirectHandle_String_(*DirectHandleSmallVector_String__10::op_index(container, i as usize));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"string->ToNumber(context).ToLocalChecked()->Value()".as_ptr(),
                &raw const i,
                &Number::Value(Local::<Number>::op_arrow(&MaybeLocal::<Number>::ToLocalChecked(&mut Value::ToNumber(
                    Local::<String_>::op_arrow(&raw const string) as *const Value,
                    context,
                )))),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn TestContainerOfDirectHandles_DirectHandleVector_String_(
    isolate: *mut Isolate,
    container: *mut DirectHandleVector<crate::src::objects::string::String_>,
    capacity: i32,
) {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let context = Context::New(
        v8_isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::local!(scope, Context_Scope);
    Context_Scope::ctor(scope, context);
    let _scope = rt::guard(scope);
    for i in 0..capacity {
        rt::local!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        ostream::op_shl_i32(os as *mut ostream, i);
        {
            rt::temp!(t_1, string);
            DirectHandleVector::<crate::src::objects::string::String_>::push_back(
                container,
                DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        string::__Cr_c_str_const_e0295({
                            ostringstream::str__const(t_1.p(), os);
                            t_1.live()
                        }),
                        allocation_type::kYoung,
                    ),
                ),
            );
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"static_cast<size_t>(capacity)".as_ptr(),
            c"container.size()".as_ptr(),
            &(capacity as usize),
            &DirectHandleVector::<crate::src::objects::string::String_>::size(container),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_2, Message);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_2.p());
                let a_3 = t_2.live() as *const Message;
                AssertHelper::ctor(
                    t_4.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                    327,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
        }
    }
    let mut begin_1 = DirectHandleVector::<crate::src::objects::string::String_>::begin(container);
    let end_1 = DirectHandleVector::<crate::src::objects::string::String_>::end(container);
    while !WrappedIterator_8bc9::internal_op_eq_T_const_1692_250b7(&raw const begin_1, &raw const end_1) {
        let string = *begin_1.internal_op_deref_const_f1dff();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(string.is_null()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"string.is_null()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        WrappedIterator_8bc9::internal_op_inc_44c09(&raw mut begin_1);
    }
    let mut i: i32 = 0;
    while i < capacity {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_u32_u32(
                &raw mut gtest_ar,
                c"container[i]->length()".as_ptr(),
                c"0u".as_ptr(),
                &crate::src::objects::string::String_::length(
                    (*DirectHandleVector::<crate::src::objects::string::String_>::op_index(container, i as usize))
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                ),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGT_u32_u32(
                &raw mut gtest_ar,
                c"(*container[i])->length()".as_ptr(),
                c"0u".as_ptr(),
                &crate::src::objects::string::String_::length(
                    (*DirectHandleVector::<crate::src::objects::string::String_>::op_index(container, i as usize))
                        .internal_op_deref_const_6bcd5()
                        .op_arrow(),
                ),
                &0,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        let string = Utils::ToLocal_DirectHandle_String_(
            *DirectHandleVector::<crate::src::objects::string::String_>::op_index(container, i as usize),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_f64(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"string->ToNumber(context).ToLocalChecked()->Value()".as_ptr(),
                &raw const i,
                &Number::Value(Local::<Number>::op_arrow(&MaybeLocal::<Number>::ToLocalChecked(&mut Value::ToNumber(
                    Local::<String_>::op_arrow(&raw const string) as *const Value,
                    context,
                )))),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerBackgroundThread<Container> {
    pub base: ParkingThread,
    pub isolate_: *mut Isolate,
    pub capacity_: i32,
    pub _of: std::marker::PhantomData<Container>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainerBackgroundThread_vtable<Container> {
    pub destroy: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub delete: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub Run: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub Dispatch: unsafe fn(*mut ContainerBackgroundThread<Container>),
    pub _of: std::marker::PhantomData<Container>,
}

pub static ContainerBackgroundThread_8e12_VTABLE: rt::Const<(
    rt::VTable<ContainerBackgroundThread_vtable<DirectHandleSmallVector_HeapNumber_10>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContainerBackgroundThread_vtable::<DirectHandleSmallVector_HeapNumber_10> {
        destroy: ContainerBackgroundThread::<DirectHandleSmallVector_HeapNumber_10>::local_dtor_f633f,
        delete: |p0| unsafe {
            ContainerBackgroundThread::<DirectHandleSmallVector_HeapNumber_10>::local_dtor_f633f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ContainerBackgroundThread::<DirectHandleSmallVector_HeapNumber_10>::local_Run_49ada,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        _of: std::marker::PhantomData,
    },
},));

impl ContainerBackgroundThread<DirectHandleSmallVector_HeapNumber_10> {
    #[inline]
    pub unsafe fn local_dtor_f633f(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn local_ctor_Isolate_ptr_i32_8e95d(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"ContainerBackgroundThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const ContainerBackgroundThread_8e12_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).capacity_ = capacity;
    }

    #[inline]
    pub unsafe fn local_Run_49ada(this: *mut Self) {
        {
            rt::local!(isolate, LocalIsolate);
            LocalIsolate::ctor(
                isolate,
                (*this).isolate_,
                thread_kind::kBackground,
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _isolate = rt::guard(isolate);
            let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(isolate));
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(handle_scope, isolate);
            let _handle_scope = rt::guard(handle_scope);
            rt::local!(container, DirectHandleSmallVector_HeapNumber_10);
            DirectHandleSmallVector_HeapNumber_10::ctor::<LocalIsolate, { base_kInlineSize_ce903 }>(container, isolate);
            let _container = rt::guard(container);
            let mut i: i32 = 0;
            while i < (*this).capacity_ {
                DirectHandleSmallVector_HeapNumber_10::push_back(
                    container,
                    DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<LocalFactory>::NewHeapNumber_1(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        i as f64,
                    )),
                );
                i = i.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(capacity_)".as_ptr(),
                    c"container.size()".as_ptr(),
                    &((*this).capacity_ as usize),
                    &DirectHandleSmallVector_HeapNumber_10::size(container),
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
                            c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            366,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let mut begin_1 = DirectHandleSmallVector_HeapNumber_10::begin(container);
            let end_1 = DirectHandleSmallVector_HeapNumber_10::end(container);
            while !begin_1.internal_op_eq_T_const_1692_47631(&raw const end_1) {
                let number = begin_1.internal_op_deref_const_421d1() as *const DirectHandle<HeapNumber>;
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0((*number).is_null()),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_7, string);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_6.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                    __size_: 52,
                                    _of: std::marker::PhantomData,
                                },
                                369,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_7.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"number.is_null()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_7.live()
                                }),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                WrappedIterator_4d69::internal_op_inc_2ec0d(&raw mut begin_1);
            }
            let mut i: i32 = 0;
            while i < (*this).capacity_ {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_f64(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"container[i]->value()".as_ptr(),
                        &raw const i,
                        &HeapNumber::value(
                            (*DirectHandleSmallVector_HeapNumber_10::op_index(container, i as usize))
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
                        ),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_8, Message);
                            rt::temp!(t_10, AssertHelper);
                            Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const Message;
                            AssertHelper::ctor(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                372,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_f64(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"(*container[i])->value()".as_ptr(),
                        &raw const i,
                        &HeapNumber::value(
                            (*DirectHandleSmallVector_HeapNumber_10::op_index(container, i as usize))
                                .internal_op_deref_const_6bcd5()
                                .op_arrow(),
                        ),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                373,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

pub static ContainerBackgroundThread_DirectHandleVector_HeapNumber_VTABLE: rt::Const<(
    rt::VTable<ContainerBackgroundThread_vtable<DirectHandleVector<HeapNumber>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContainerBackgroundThread_vtable::<DirectHandleVector<HeapNumber>> {
        destroy: ContainerBackgroundThread::<DirectHandleVector<HeapNumber>>::local_dtor_466ce,
        delete: |p0| unsafe {
            ContainerBackgroundThread::<DirectHandleVector<HeapNumber>>::local_dtor_466ce(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: ContainerBackgroundThread::<DirectHandleVector<HeapNumber>>::local_Run_756ef,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        _of: std::marker::PhantomData,
    },
},));

impl ContainerBackgroundThread<DirectHandleVector<HeapNumber>> {
    #[inline]
    pub unsafe fn local_dtor_466ce(this: *mut Self) { ParkingThread::dtor(this as *mut ParkingThread); }

    #[inline]
    pub unsafe fn local_ctor_Isolate_ptr_i32_d65d1(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"ContainerBackgroundThread".as_ptr(), 0),
        );
        *(this as *mut *const rt::Table) =
            &raw const ContainerBackgroundThread_DirectHandleVector_HeapNumber_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).capacity_ = capacity;
    }

    #[inline]
    pub unsafe fn local_Run_756ef(this: *mut Self) {
        {
            rt::local!(isolate, LocalIsolate);
            LocalIsolate::ctor(
                isolate,
                (*this).isolate_,
                thread_kind::kBackground,
                Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
            );
            let _isolate = rt::guard(isolate);
            let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(isolate));
            rt::local!(handle_scope, LocalHandleScope);
            LocalHandleScope::ctor_LocalIsolate_ptr(handle_scope, isolate);
            let _handle_scope = rt::guard(handle_scope);
            let mut container = DirectHandleVector::<HeapNumber>::new_T::<LocalIsolate>(isolate);
            let _container = rt::guard(&raw mut container);
            let mut i: i32 = 0;
            while i < (*this).capacity_ {
                DirectHandleVector::<HeapNumber>::push_back(
                    &raw mut container,
                    DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(FactoryBase::<LocalFactory>::NewHeapNumber_1(
                        LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                        i as f64,
                    )),
                );
                i = i.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"static_cast<size_t>(capacity_)".as_ptr(),
                    c"container.size()".as_ptr(),
                    &((*this).capacity_ as usize),
                    &DirectHandleVector::<HeapNumber>::size(&raw const container),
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
                            c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                            366,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let mut begin_1 = DirectHandleVector::<HeapNumber>::begin(&raw mut container);
            let end_1 = DirectHandleVector::<HeapNumber>::end(&raw mut container);
            while !WrappedIterator_7896::internal_op_eq_T_const_1692_250b7(&raw const begin_1, &raw const end_1) {
                let number = begin_1.internal_op_deref_const_f1dff() as *const DirectHandle<HeapNumber>;
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0((*number).is_null()),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_4, Message);
                            rt::temp!(t_7, string);
                            rt::temp!(t_6, AssertHelper);
                            Message::ctor(t_4.p());
                            let a_5 = t_4.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_6.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                    __size_: 52,
                                    _of: std::marker::PhantomData,
                                },
                                369,
                                string::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_7.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"number.is_null()".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_7.live()
                                }),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
                WrappedIterator_7896::internal_op_inc_44c09(&raw mut begin_1);
            }
            let mut i: i32 = 0;
            while i < (*this).capacity_ {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_f64(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"container[i]->value()".as_ptr(),
                        &raw const i,
                        &HeapNumber::value(
                            (*DirectHandleVector::<HeapNumber>::op_index(&raw mut container, i as usize))
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow(),
                        ),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_8, Message);
                            rt::temp!(t_10, AssertHelper);
                            Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const Message;
                            AssertHelper::ctor(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                372,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_f64(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"(*container[i])->value()".as_ptr(),
                        &raw const i,
                        &HeapNumber::value(
                            (*DirectHandleVector::<HeapNumber>::op_index(&raw mut container, i as usize))
                                .internal_op_deref_const_6bcd5()
                                .op_arrow(),
                        ),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_11, Message);
                            rt::temp!(t_13, AssertHelper);
                            Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const Message;
                            AssertHelper::ctor(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(),
                                373,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_Vector_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_Vector_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTest_Vector_Test),
    pub delete: unsafe fn(*mut DirectHandlesContainerTest_Vector_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesContainerTest_Vector_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesContainerTest_Vector_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesContainerTest_Vector_Test),
    pub Setup: unsafe fn(*mut DirectHandlesContainerTest_Vector_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesContainerTest_Vector_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTest_Vector_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTest_Vector_Test_vtable {
        destroy: DirectHandlesContainerTest_Vector_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesContainerTest_Vector_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesContainerTest_Vector_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesContainerTest_Vector_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesContainerTest_Vector_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let mut vec =
                DirectHandleVector::<crate::src::objects::string::String_>::new_T::<Isolate>(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ));
            let _vec = rt::guard(&raw mut vec);
            TestContainerOfDirectHandles_DirectHandleVector_String_(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut vec,
                42,
            );
        }
    }
}

pub static DirectHandlesContainerTest_Vector_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandlesContainerTest_Vector_Test_test_info_() {
    *DirectHandlesContainerTest_Vector_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a1e9);
        string::ctor_0(t_1.p(), c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Vector".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 385);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 385), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 385), unique_ptr_a1e9::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesContainerTest_Vector_Test>>(TestFactoryImpl::<DirectHandlesContainerTest_Vector_Test>::internal_new_aa773());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTest_Vector_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_SmallVectorSmall_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_SmallVectorSmall_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmall_Test),
    pub delete: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmall_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmall_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmall_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmall_Test),
    pub Setup:
        unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesContainerTest_SmallVectorSmall_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTest_SmallVectorSmall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTest_SmallVectorSmall_Test_vtable {
        destroy: DirectHandlesContainerTest_SmallVectorSmall_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesContainerTest_SmallVectorSmall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesContainerTest_SmallVectorSmall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesContainerTest_SmallVectorSmall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesContainerTest_SmallVectorSmall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            rt::local!(vec, DirectHandleSmallVector_String__10);
            DirectHandleSmallVector_String__10::ctor::<Isolate, { base_kInlineSize_ce903 }>(
                vec,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _vec = rt::guard(vec);
            TestContainerOfDirectHandles_c98f(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                vec,
                7,
            );
        }
    }
}

pub static DirectHandlesContainerTest_SmallVectorSmall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandlesContainerTest_SmallVectorSmall_Test_test_info_() {
    *DirectHandlesContainerTest_SmallVectorSmall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec34);
        string::ctor_0(t_1.p(), c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"SmallVectorSmall".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 394);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 394), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 394), unique_ptr_ec34::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesContainerTest_SmallVectorSmall_Test>>(TestFactoryImpl::<DirectHandlesContainerTest_SmallVectorSmall_Test>::internal_new_14760());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTest_SmallVectorSmall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_SmallVectorBig_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_SmallVectorBig_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBig_Test),
    pub delete: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBig_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBig_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBig_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBig_Test),
    pub Setup:
        unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBig_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesContainerTest_SmallVectorBig_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTest_SmallVectorBig_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTest_SmallVectorBig_Test_vtable {
        destroy: DirectHandlesContainerTest_SmallVectorBig_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesContainerTest_SmallVectorBig_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesContainerTest_SmallVectorBig_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesContainerTest_SmallVectorBig_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesContainerTest_SmallVectorBig_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let _scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            rt::local!(vec, DirectHandleSmallVector_String__10);
            DirectHandleSmallVector_String__10::ctor::<Isolate, { base_kInlineSize_ce903 }>(
                vec,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _vec = rt::guard(vec);
            TestContainerOfDirectHandles_c98f(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                vec,
                42,
            );
        }
    }
}

pub static DirectHandlesContainerTest_SmallVectorBig_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandlesContainerTest_SmallVectorBig_Test_test_info_() {
    *DirectHandlesContainerTest_SmallVectorBig_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9b7);
        string::ctor_0(t_1.p(), c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"SmallVectorBig".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 403);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 403), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 403), unique_ptr_f9b7::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesContainerTest_SmallVectorBig_Test>>(TestFactoryImpl::<DirectHandlesContainerTest_SmallVectorBig_Test>::internal_new_d91af());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTest_SmallVectorBig_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_VectorInBackgroundThread_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_VectorInBackgroundThread_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTest_VectorInBackgroundThread_Test),
    pub delete: unsafe fn(*mut DirectHandlesContainerTest_VectorInBackgroundThread_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesContainerTest_VectorInBackgroundThread_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesContainerTest_VectorInBackgroundThread_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesContainerTest_VectorInBackgroundThread_Test),
    pub Setup: unsafe fn(
        *mut DirectHandlesContainerTest_VectorInBackgroundThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesContainerTest_VectorInBackgroundThread_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTest_VectorInBackgroundThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTest_VectorInBackgroundThread_Test_vtable {
        destroy: DirectHandlesContainerTest_VectorInBackgroundThread_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesContainerTest_VectorInBackgroundThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesContainerTest_VectorInBackgroundThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesContainerTest_VectorInBackgroundThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesContainerTest_VectorInBackgroundThread_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut thread = make_unique_54d4(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            42,
        );
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
        ParkingThread::ParkedJoin_LocalIsolate_ptr(
            thread.op_arrow() as *mut ParkingThread,
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
    }
}

pub static DirectHandlesContainerTest_VectorInBackgroundThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DirectHandlesContainerTest_VectorInBackgroundThread_Test_test_info_() {
    *DirectHandlesContainerTest_VectorInBackgroundThread_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_615d);
        string::ctor_0(t_1.p(), c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"VectorInBackgroundThread".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 412);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 412), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 412), unique_ptr_615d::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesContainerTest_VectorInBackgroundThread_Test>>(TestFactoryImpl::<DirectHandlesContainerTest_VectorInBackgroundThread_Test>::internal_new_34360());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTest_VectorInBackgroundThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test),
    pub delete: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test),
    pub Setup: unsafe fn(
        *mut DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test_vtable {
        destroy: DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut thread = make_unique_3928(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            7,
        );
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
        ParkingThread::ParkedJoin_LocalIsolate_ptr(
            thread.op_arrow() as *mut ParkingThread,
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
    }
}

pub static DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test_test_info_() {
    *DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63ed);
        string::ctor_0(t_1.p(), c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"SmallVectorSmallInBackgroundThread".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 420);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 420), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 420), unique_ptr_63ed::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test>>(TestFactoryImpl::<DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test>::internal_new_368a1());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTest_SmallVectorSmallInBackgroundThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test),
    pub delete: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test),
    pub SetUp: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test),
    pub TearDown: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test),
    pub TestBody: unsafe fn(*mut DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test),
    pub Setup: unsafe fn(
        *mut DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test_vtable {
        destroy: DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test::dtor,
        delete: |p0| unsafe {
            DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut thread = make_unique_3928(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            42,
        );
        let _thread = rt::guard(&raw mut thread);
        rt::check!(Thread::Start(&raw mut (*thread.op_arrow()).base.base.base), V8_Fatal, c"thread->Start()");
        ParkingThread::ParkedJoin_LocalIsolate_ptr(
            thread.op_arrow() as *mut ParkingThread,
            Isolate::main_thread_local_isolate(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
    }
}

pub static DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test_test_info_() {
    *DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6696_f6696);
        string::ctor_0(t_1.p(), c"DirectHandlesContainerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"SmallVectorBigInBackgroundThread".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 428);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 428), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 428), __Cr_unique_ptr_6696_f6696::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test>>(TestFactoryImpl::<DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test>::internal_new_05b97());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandlesContainerTest_SmallVectorBigInBackgroundThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTest_UninitializedMinorGC_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTest_UninitializedMinorGC_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandleVectorTest_UninitializedMinorGC_Test),
    pub delete: unsafe fn(*mut DirectHandleVectorTest_UninitializedMinorGC_Test),
    pub SetUp: unsafe fn(*mut DirectHandleVectorTest_UninitializedMinorGC_Test),
    pub TearDown: unsafe fn(*mut DirectHandleVectorTest_UninitializedMinorGC_Test),
    pub TestBody: unsafe fn(*mut DirectHandleVectorTest_UninitializedMinorGC_Test),
    pub Setup:
        unsafe fn(*mut DirectHandleVectorTest_UninitializedMinorGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandleVectorTest_UninitializedMinorGC_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandleVectorTest_UninitializedMinorGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandleVectorTest_UninitializedMinorGC_Test_vtable {
        destroy: DirectHandleVectorTest_UninitializedMinorGC_Test::dtor,
        delete: |p0| unsafe {
            DirectHandleVectorTest_UninitializedMinorGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandleVectorTest_UninitializedMinorGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandleVectorTest_UninitializedMinorGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandleVectorTest_UninitializedMinorGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(vec, DirectHandleVector<crate::src::objects::string::String_>);
        DirectHandleVector::<crate::src::objects::string::String_>::ctor_Isolate_ptr(
            vec,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            10,
        );
        let _vec = rt::guard(vec);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMinorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
    }
}

pub static DirectHandleVectorTest_UninitializedMinorGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandleVectorTest_UninitializedMinorGC_Test_test_info_() {
    *DirectHandleVectorTest_UninitializedMinorGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8d78);
        string::ctor_0(t_1.p(), c"DirectHandleVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"UninitializedMinorGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 476);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 476), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 476), unique_ptr_8d78::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandleVectorTest_UninitializedMinorGC_Test>>(TestFactoryImpl::<DirectHandleVectorTest_UninitializedMinorGC_Test>::internal_new_baa49());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandleVectorTest_UninitializedMinorGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTest_UninitializedMajorGC_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVectorTest_UninitializedMajorGC_Test_vtable {
    pub destroy: unsafe fn(*mut DirectHandleVectorTest_UninitializedMajorGC_Test),
    pub delete: unsafe fn(*mut DirectHandleVectorTest_UninitializedMajorGC_Test),
    pub SetUp: unsafe fn(*mut DirectHandleVectorTest_UninitializedMajorGC_Test),
    pub TearDown: unsafe fn(*mut DirectHandleVectorTest_UninitializedMajorGC_Test),
    pub TestBody: unsafe fn(*mut DirectHandleVectorTest_UninitializedMajorGC_Test),
    pub Setup:
        unsafe fn(*mut DirectHandleVectorTest_UninitializedMajorGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DirectHandleVectorTest_UninitializedMajorGC_Test_VTABLE: rt::Const<(
    rt::VTable<DirectHandleVectorTest_UninitializedMajorGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DirectHandleVectorTest_UninitializedMajorGC_Test_vtable {
        destroy: DirectHandleVectorTest_UninitializedMajorGC_Test::dtor,
        delete: |p0| unsafe {
            DirectHandleVectorTest_UninitializedMajorGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DirectHandleVectorTest_UninitializedMajorGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DirectHandleVectorTest_UninitializedMajorGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const DirectHandleVectorTest_UninitializedMajorGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        rt::local!(vec, DirectHandleVector<crate::src::objects::string::String_>);
        DirectHandleVector::<crate::src::objects::string::String_>::ctor_Isolate_ptr(
            vec,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            10,
        );
        let _vec = rt::guard(vec);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
    }
}

pub static DirectHandleVectorTest_UninitializedMajorGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DirectHandleVectorTest_UninitializedMajorGC_Test_test_info_() {
    *DirectHandleVectorTest_UninitializedMajorGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9921);
        string::ctor_0(t_1.p(), c"DirectHandleVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"UninitializedMajorGC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                string::ctor_0(t_3.p(), c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 482);
            t_2.live()
        }, internal_GetTypeId_TestWithIsolate_417_8eb79(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 482), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/direct-handles-unittest.cc".as_ptr(), 482), unique_ptr_9921::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<DirectHandleVectorTest_UninitializedMajorGC_Test>>(TestFactoryImpl::<DirectHandleVectorTest_UninitializedMajorGC_Test>::internal_new_ecbe2());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DirectHandleVectorTest_UninitializedMajorGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}
