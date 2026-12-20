// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-array-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_container::{Array, Array_CallbackResult, array_callback_result};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::{PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{None_, Object, ReadOnly, side_effect_type};
use crate::include::v8_primitive::{Boolean, Name, Number, String_, String__Utf8Value, new_string_type};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1604_b1604, __Cr_unique_ptr_a757_0a757, make_unique_T_712, unique_ptr_11a3, unique_ptr_213e,
    unique_ptr_68d8, unique_ptr_a002, unique_ptr_abcc, unique_ptr_e437,
};
use crate::lib::__vector::vector::{vector_pair_u32_string, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value_PropertyCallbackInfo_Value_ref};
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_i32_455_c5fa3, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::copies::base::logging::{CmpEQImpl_i32_f64, CmpEQImpl_usize_i32};
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, HOLEY_DOUBLE_ELEMENTS, HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS,
    HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS, HOLEY_SMI_ELEMENTS, PACKED_DOUBLE_ELEMENTS, PACKED_ELEMENTS,
    PACKED_FROZEN_ELEMENTS, PACKED_NONEXTENSIBLE_ELEMENTS, PACKED_SEALED_ELEMENTS, PACKED_SMI_ELEMENTS,
};
use crate::src::objects::js_objects::JSObject;
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_ref_string_ref;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_string_ref_const_i8_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithContext;
use crate::test_::unittests::interpreter::interpreter_tester::CompileRun;
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::libc__::src::src::string::{to_string_f64, to_string_isize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateEmpty_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayTest_IterateEmpty_Test),
    pub delete: unsafe fn(*mut ArrayTest_IterateEmpty_Test),
    pub SetUp: unsafe fn(*mut ArrayTest_IterateEmpty_Test),
    pub TearDown: unsafe fn(*mut ArrayTest_IterateEmpty_Test),
    pub TestBody: unsafe fn(*mut ArrayTest_IterateEmpty_Test),
    pub Setup: unsafe fn(*mut ArrayTest_IterateEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayTest_IterateEmpty_Test_VTABLE: rt::Const<(rt::VTable<ArrayTest_IterateEmpty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayTest_IterateEmpty_Test_vtable {
            destroy: ArrayTest_IterateEmpty_Test::dtor,
            delete: |p0| unsafe {
                ArrayTest_IterateEmpty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ArrayTest_IterateEmpty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ArrayTest_IterateEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ArrayTest_IterateEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let array = Array::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let unreachable_callback =
            ArrayTest_IterateEmpty_Test_TestBody_Lambda::to_fn(&ArrayTest_IterateEmpty_Test_TestBody_Lambda {
                _empty: 0,
            });
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                unreachable_callback,
                std::ptr::null_mut::<rt::c_void>()
            )
            .IsJust(),
            V8_Fatal,
            c"array->Iterate(context(), unreachable_callback, nullptr).IsJust()"
        );
    }
}

pub static ArrayTest_IterateEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayTest_IterateEmpty_Test_test_info_() {
    *ArrayTest_IterateEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_abcc);
        string::ctor_0(t_1.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IterateEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                23,
            ),
            unique_ptr_abcc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ArrayTest_IterateEmpty_Test>>(TestFactoryImpl::<
                    ArrayTest_IterateEmpty_Test,
                >::internal_new_cd429(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayTest_IterateEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateEmpty_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ArrayTest_IterateEmpty_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateOneElement_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateOneElement_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayTest_IterateOneElement_Test),
    pub delete: unsafe fn(*mut ArrayTest_IterateOneElement_Test),
    pub SetUp: unsafe fn(*mut ArrayTest_IterateOneElement_Test),
    pub TearDown: unsafe fn(*mut ArrayTest_IterateOneElement_Test),
    pub TestBody: unsafe fn(*mut ArrayTest_IterateOneElement_Test),
    pub Setup: unsafe fn(*mut ArrayTest_IterateOneElement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayTest_IterateOneElement_Test_VTABLE: rt::Const<(rt::VTable<ArrayTest_IterateOneElement_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayTest_IterateOneElement_Test_vtable {
            destroy: ArrayTest_IterateOneElement_Test::dtor,
            delete: |p0| unsafe {
                ArrayTest_IterateOneElement_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ArrayTest_IterateOneElement_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ArrayTest_IterateOneElement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ArrayTest_IterateOneElement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let smi_array = Array::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let double_array = Array::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let object_array = Array::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let dictionary_array = Array::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let mut data = ArrayTest_IterateOneElement_Test_TestBody_Data {
            sentinel: 42,
            context: WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            isolate: WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            invocation_count: 0,
        };
        let kSmi = Local::<Value>::new_T_373::<Number>(Number::New_i32(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            333,
        ));
        let kIndex: u32 = 3;
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                Local::<Array>::op_arrow(&raw const smi_array) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                kIndex,
                kSmi
            )),
            V8_Fatal,
            c"smi_array->Set(context(), kIndex, kSmi).FromJust()"
        );
        let smi_callback = ArrayTest_IterateOneElement_Test_TestBody_Lambda_51::to_fn(
            &ArrayTest_IterateOneElement_Test_TestBody_Lambda_51 { _empty: 0 },
        );
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const smi_array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                smi_callback,
                &raw mut data as *mut rt::c_void
            )
            .IsJust(),
            V8_Fatal,
            c"smi_array->Iterate(context(), smi_callback, &data).IsJust()"
        );
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(kIndex.wrapping_add(1), data.invocation_count);
        rt::check!(_cmp, V8_Fatal, c"kIndex + 1 == data.invocation_count");
        let kDouble = Local::<Value>::new_T_373::<Number>(Number::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            1.5,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                Local::<Array>::op_arrow(&raw const double_array) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                kIndex,
                kDouble
            )),
            V8_Fatal,
            c"double_array->Set(context(), kIndex, kDouble).FromJust()"
        );
        let double_callback = ArrayTest_IterateOneElement_Test_TestBody_Lambda_68::to_fn(
            &ArrayTest_IterateOneElement_Test_TestBody_Lambda_68 { _empty: 0 },
        );
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const double_array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                double_callback,
                &raw mut data as *mut rt::c_void
            )
            .IsJust(),
            V8_Fatal,
            c"double_array->Iterate(context(), double_callback, &data).IsJust()"
        );
        // An "object" in the ElementsKind sense.
        let kObject = Local::<Value>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<4, 4>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"foo".as_ptr() as *const [i8; 4],
            new_string_type::kNormal,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                Local::<Array>::op_arrow(&raw const object_array) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                kIndex,
                kObject
            )),
            V8_Fatal,
            c"object_array->Set(context(), kIndex, kObject).FromJust()"
        );
        let object_callback = ArrayTest_IterateOneElement_Test_TestBody_Lambda_84::to_fn(
            &ArrayTest_IterateOneElement_Test_TestBody_Lambda_84 { _empty: 0 },
        );
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const object_array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                object_callback,
                &raw mut data as *mut rt::c_void
            )
            .IsJust(),
            V8_Fatal,
            c"object_array->Iterate(context(), object_callback, &data).IsJust()"
        );
        let zero = String_::NewFromUtf8Literal_i8_array_ref::<2, 2>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"0".as_ptr() as *const [i8; 2],
            new_string_type::kNormal,
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::DefineOwnProperty(
                Local::<Array>::op_arrow(&raw const dictionary_array) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Name>::new_T_373::<String_>(zero),
                kSmi,
                ReadOnly
            )),
            V8_Fatal,
            c"dictionary_array->DefineOwnProperty(context(), zero, kSmi, v8::ReadOnly) .FromJust()"
        );
        let dictionary_callback = ArrayTest_IterateOneElement_Test_TestBody_Lambda_102::to_fn(
            &ArrayTest_IterateOneElement_Test_TestBody_Lambda_102 { _empty: 0 },
        );
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const dictionary_array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                dictionary_callback,
                &raw mut data as *mut rt::c_void
            )
            .IsJust(),
            V8_Fatal,
            c"dictionary_array->Iterate(context(), dictionary_callback, &data) .IsJust()"
        );
    }
}

pub static ArrayTest_IterateOneElement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayTest_IterateOneElement_Test_test_info_() {
    *ArrayTest_IterateOneElement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_11a3);
        string::ctor_0(t_1.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IterateOneElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_11a3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ArrayTest_IterateOneElement_Test>>(TestFactoryImpl::<
                    ArrayTest_IterateOneElement_Test,
                >::internal_new_91921(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayTest_IterateOneElement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateOneElement_Test_TestBody_Data {
    pub sentinel: i32,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub invocation_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateOneElement_Test_TestBody_Lambda_51 {
    pub _empty: u8,
}

impl ArrayTest_IterateOneElement_Test_TestBody_Lambda_51 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let d = data as *mut ArrayTest_IterateOneElement_Test_TestBody_Data;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(42, (*d).sentinel);
        rt::check!(_cmp, V8_Fatal, c"42 == d->sentinel");
        (*d).invocation_count = (*d).invocation_count.wrapping_add(1);
        if index != 3 {
            rt::check!(
                Value::IsUndefined(Local::<Value>::op_arrow(&raw const element)),
                V8_Fatal,
                c"element->IsUndefined()"
            );
            return array_callback_result::kContinue;
        }
        let _cmp = CmpEQImpl_i32_f64(
            333,
            Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&raw const element),
                (*d).context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"333 == element->NumberValue(d->context).FromJust()");
        array_callback_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateOneElement_Test_TestBody_Lambda_68 {
    pub _empty: u8,
}

impl ArrayTest_IterateOneElement_Test_TestBody_Lambda_68 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let d = data as *mut ArrayTest_IterateOneElement_Test_TestBody_Data;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(42, (*d).sentinel);
        rt::check!(_cmp, V8_Fatal, c"42 == d->sentinel");
        if index != 3 {
            rt::check!(
                Value::IsUndefined(Local::<Value>::op_arrow(&raw const element)),
                V8_Fatal,
                c"element->IsUndefined()"
            );
            return array_callback_result::kContinue;
        }
        let _cmp = CmpEQImpl_f64_f64(
            1.5,
            Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&raw const element),
                (*d).context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"1.5 == element->NumberValue(d->context).FromJust()");
        array_callback_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateOneElement_Test_TestBody_Lambda_84 {
    pub _empty: u8,
}

impl ArrayTest_IterateOneElement_Test_TestBody_Lambda_84 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let d = data as *mut ArrayTest_IterateOneElement_Test_TestBody_Data;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(42, (*d).sentinel);
        rt::check!(_cmp, V8_Fatal, c"42 == d->sentinel");
        if index != 3 {
            rt::check!(
                Value::IsUndefined(Local::<Value>::op_arrow(&raw const element)),
                V8_Fatal,
                c"element->IsUndefined()"
            );
            return array_callback_result::kContinue;
        }
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(3, index);
        rt::check!(_cmp, V8_Fatal, c"kIndex == index");
        let str_ = MaybeLocal::<String_>::ToLocalChecked(&mut Value::ToString(
            Local::<Value>::op_arrow(&raw const element),
            (*d).context,
        ));
        let _cmp: bool = {
            rt::temp!(t_1, String__Utf8Value);
            base_CmpEQImpl_T_T_424_52daf(
                0,
                strcmp(
                    c"foo".as_ptr(),
                    String__Utf8Value::op_deref({
                        String__Utf8Value::ctor(t_1.p(), (*d).isolate, Local::<Value>::new_T_373::<String_>(str_));
                        t_1.live()
                    }),
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"foo\", *String::Utf8Value(d->isolate, str))");
        array_callback_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateOneElement_Test_TestBody_Lambda_102 {
    pub _empty: u8,
}

impl ArrayTest_IterateOneElement_Test_TestBody_Lambda_102 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let d = data as *mut ArrayTest_IterateOneElement_Test_TestBody_Data;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(42, (*d).sentinel);
        rt::check!(_cmp, V8_Fatal, c"42 == d->sentinel");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 == index");
        let _cmp = CmpEQImpl_i32_f64(
            333,
            Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&raw const element),
                (*d).context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"333 == element->NumberValue(d->context).FromJust()");
        array_callback_result::kContinue
    }
}

pub unsafe fn GetElement(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    rt::check!(
        ValidateCallbackInfo_Value_PropertyCallbackInfo_Value_ref(info),
        V8_Fatal,
        c"i::ValidateCallbackInfo(info)"
    );
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let zero_str = String_::NewFromUtf8Literal_i8_array_ref::<2, 2>(
        isolate,
        c"0".as_ptr() as *const [i8; 2],
        new_string_type::kNormal,
    );
    let zero_num = Local::<Value>::new_T_373::<Number>(Number::New_i32(isolate, 123));
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<Name>::op_arrow(&raw const name) as *const Value,
            Isolate::GetCurrentContext(isolate),
            Local::<Value>::new_T_373::<String_>(zero_str)
        )),
        V8_Fatal,
        c"name->Equals(isolate->GetCurrentContext(), zero_str).FromJust()"
    );
    ReturnValue::<Value>::Set_T::<Value>(
        &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
            { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        zero_num,
    );
}

pub unsafe fn GetElement_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) { GetElement(rt::same_bytes(p0), p1) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateAccessorElements_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateAccessorElements_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayTest_IterateAccessorElements_Test),
    pub delete: unsafe fn(*mut ArrayTest_IterateAccessorElements_Test),
    pub SetUp: unsafe fn(*mut ArrayTest_IterateAccessorElements_Test),
    pub TearDown: unsafe fn(*mut ArrayTest_IterateAccessorElements_Test),
    pub TestBody: unsafe fn(*mut ArrayTest_IterateAccessorElements_Test),
    pub Setup: unsafe fn(*mut ArrayTest_IterateAccessorElements_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayTest_IterateAccessorElements_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayTest_IterateAccessorElements_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTest_IterateAccessorElements_Test_vtable {
        destroy: ArrayTest_IterateAccessorElements_Test::dtor,
        delete: |p0| unsafe {
            ArrayTest_IterateAccessorElements_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayTest_IterateAccessorElements_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayTest_IterateAccessorElements_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ArrayTest_IterateAccessorElements_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // {SetAccessor} doesn't automatically set the length.
        let array = Array::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            1,
        );
        let mut data = ArrayTest_IterateAccessorElements_Test_TestBody_Data {
            sentinel: 42,
            context: WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            isolate: WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        };
        let zero = String_::NewFromUtf8Literal_i8_array_ref::<2, 2>(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            c"0".as_ptr() as *const [i8; 2],
            new_string_type::kNormal,
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::SetNativeDataProperty(
                Local::<Array>::op_arrow(&raw const array) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                Local::<Name>::new_T_373::<String_>(zero),
                Some(GetElement_plain),
                None,
                Local::<Data>::new(),
                None_,
                side_effect_type::kHasSideEffect,
                side_effect_type::kHasSideEffect
            )),
            V8_Fatal,
            c"array->SetNativeDataProperty(context(), zero, GetElement).FromJust()"
        );
        let callback = ArrayTest_IterateAccessorElements_Test_TestBody_Lambda::to_fn(
            &ArrayTest_IterateAccessorElements_Test_TestBody_Lambda { _empty: 0 },
        );
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                callback,
                &raw mut data as *mut rt::c_void
            )
            .IsJust(),
            V8_Fatal,
            c"array->Iterate(context(), callback, &data).IsJust()"
        );
        // Callback has been called at least once.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(234, data.sentinel);
        rt::check!(_cmp, V8_Fatal, c"234 == data.sentinel");
    }
}

pub static ArrayTest_IterateAccessorElements_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayTest_IterateAccessorElements_Test_test_info_() {
    *ArrayTest_IterateAccessorElements_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a002);
            string::ctor_0(t_1.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IterateAccessorElements".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        123,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    123,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    123,
                ),
                unique_ptr_a002::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ArrayTest_IterateAccessorElements_Test>>(
                        TestFactoryImpl::<ArrayTest_IterateAccessorElements_Test>::internal_new_febc5(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ArrayTest_IterateAccessorElements_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateAccessorElements_Test_TestBody_Data {
    pub sentinel: i32,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateAccessorElements_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ArrayTest_IterateAccessorElements_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let d = data as *mut ArrayTest_IterateAccessorElements_Test_TestBody_Data;
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 == index");
        let _cmp = CmpEQImpl_i32_f64(
            123,
            Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&raw const element),
                (*d).context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"123 == element->NumberValue(d->context).FromJust()");
        (*d).sentinel = 234;
        array_callback_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateEarlyTermination_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateEarlyTermination_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayTest_IterateEarlyTermination_Test),
    pub delete: unsafe fn(*mut ArrayTest_IterateEarlyTermination_Test),
    pub SetUp: unsafe fn(*mut ArrayTest_IterateEarlyTermination_Test),
    pub TearDown: unsafe fn(*mut ArrayTest_IterateEarlyTermination_Test),
    pub TestBody: unsafe fn(*mut ArrayTest_IterateEarlyTermination_Test),
    pub Setup: unsafe fn(*mut ArrayTest_IterateEarlyTermination_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayTest_IterateEarlyTermination_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayTest_IterateEarlyTermination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTest_IterateEarlyTermination_Test_vtable {
        destroy: ArrayTest_IterateEarlyTermination_Test::dtor,
        delete: |p0| unsafe {
            ArrayTest_IterateEarlyTermination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayTest_IterateEarlyTermination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayTest_IterateEarlyTermination_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ArrayTest_IterateEarlyTermination_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let array = Array::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            0,
        );
        let kValue = Local::<Value>::new_T_373::<Number>(Number::New_i32(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            333,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                Local::<Array>::op_arrow(&raw const array) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                0,
                kValue
            )),
            V8_Fatal,
            c"array->Set(context(), 0, kValue).FromJust()"
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                Local::<Array>::op_arrow(&raw const array) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                1,
                kValue
            )),
            V8_Fatal,
            c"array->Set(context(), 1, kValue).FromJust()"
        );
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                Local::<Array>::op_arrow(&raw const array) as *mut Object,
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                2,
                kValue
            )),
            V8_Fatal,
            c"array->Set(context(), 2, kValue).FromJust()"
        );
        let exception_callback = ArrayTest_IterateEarlyTermination_Test_TestBody_Lambda_156::to_fn(
            &ArrayTest_IterateEarlyTermination_Test_TestBody_Lambda_156 { _empty: 0 },
        );
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                exception_callback,
                std::ptr::null_mut::<rt::c_void>()
            )
            .IsNothing(),
            V8_Fatal,
            c"array->Iterate(context(), exception_callback, nullptr).IsNothing()"
        );
        let break_callback = ArrayTest_IterateEarlyTermination_Test_TestBody_Lambda_163::to_fn(
            &ArrayTest_IterateEarlyTermination_Test_TestBody_Lambda_163 { _empty: 0 },
        );
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                break_callback,
                std::ptr::null_mut::<rt::c_void>()
            )
            .IsJust(),
            V8_Fatal,
            c"array->Iterate(context(), break_callback, nullptr).IsJust()"
        );
    }
}

pub static ArrayTest_IterateEarlyTermination_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayTest_IterateEarlyTermination_Test_test_info_() {
    *ArrayTest_IterateEarlyTermination_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_68d8);
            string::ctor_0(t_1.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IterateEarlyTermination".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        147,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithContext(),
                SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    147,
                ),
                SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    147,
                ),
                unique_ptr_68d8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ArrayTest_IterateEarlyTermination_Test>>(
                        TestFactoryImpl::<ArrayTest_IterateEarlyTermination_Test>::internal_new_11b15(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ArrayTest_IterateEarlyTermination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateEarlyTermination_Test_TestBody_Lambda_156 {
    pub _empty: u8,
}

impl ArrayTest_IterateEarlyTermination_Test_TestBody_Lambda_156 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 == index");
        array_callback_result::kException
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateEarlyTermination_Test_TestBody_Lambda_163 {
    pub _empty: u8,
}

impl ArrayTest_IterateEarlyTermination_Test_TestBody_Lambda_163 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(0, index);
        rt::check!(_cmp, V8_Fatal, c"0 == index");
        array_callback_result::kBreak
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithUndefined_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithUndefined_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayTest_IterateWithUndefined_Test),
    pub delete: unsafe fn(*mut ArrayTest_IterateWithUndefined_Test),
    pub SetUp: unsafe fn(*mut ArrayTest_IterateWithUndefined_Test),
    pub TearDown: unsafe fn(*mut ArrayTest_IterateWithUndefined_Test),
    pub TestBody: unsafe fn(*mut ArrayTest_IterateWithUndefined_Test),
    pub Setup: unsafe fn(*mut ArrayTest_IterateWithUndefined_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayTest_IterateWithUndefined_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayTest_IterateWithUndefined_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTest_IterateWithUndefined_Test_vtable {
        destroy: ArrayTest_IterateWithUndefined_Test::dtor,
        delete: |p0| unsafe {
            ArrayTest_IterateWithUndefined_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayTest_IterateWithUndefined_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayTest_IterateWithUndefined_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ArrayTest_IterateWithUndefined_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let array =
            CompileRun(c"(function() { return [0.2,undefined,8.1]; })()".as_ptr()).v8_As_const_432_fa655::<Array>();
        rt::check!(
            Value::IsArray(Local::<Array>::op_arrow(&raw const array) as *const Value),
            V8_Fatal,
            c"array->IsArray()"
        );
        let mut data = ArrayTest_IterateWithUndefined_Test_TestBody_Data {
            context: WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                WithDefaultPlatformMixin<Test>,
            >(
                this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        };
        let callback = ArrayTest_IterateWithUndefined_Test_TestBody_Lambda::to_fn(
            &ArrayTest_IterateWithUndefined_Test_TestBody_Lambda { _empty: 0 },
        );
        rt::check!(
            Array::Iterate(
                Local::<Array>::op_arrow(&raw const array),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                callback,
                &raw mut data as *mut rt::c_void
            )
            .IsJust(),
            V8_Fatal,
            c"array->Iterate(context(), callback, &data).IsJust()"
        );
    }
}

pub static ArrayTest_IterateWithUndefined_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayTest_IterateWithUndefined_Test_test_info_() {
    *ArrayTest_IterateWithUndefined_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e437);
        string::ctor_0(t_1.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IterateWithUndefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    170,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                170,
            ),
            unique_ptr_e437::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ArrayTest_IterateWithUndefined_Test>>(TestFactoryImpl::<
                        ArrayTest_IterateWithUndefined_Test,
                    >::internal_new_c895a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayTest_IterateWithUndefined_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithUndefined_Test_TestBody_Data {
    pub context: Local<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithUndefined_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ArrayTest_IterateWithUndefined_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        index: u32,
        element: Local<Value>,
        data: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let d = data as *mut ArrayTest_IterateWithUndefined_Test_TestBody_Data;
        match index {
            0 => {
                let _cmp = CmpEQImpl_f64_f64(
                    Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                        Local::<Value>::op_arrow(&raw const element),
                        (*d).context,
                    )),
                    0.2,
                );
                rt::check!(_cmp, V8_Fatal, c"element->NumberValue(d->context).FromJust() == 0.2");
            }
            1 => {
                rt::check!(
                    Value::IsUndefined(Local::<Value>::op_arrow(&raw const element)),
                    V8_Fatal,
                    c"element->IsUndefined()"
                );
            }
            2 => {
                let _cmp = CmpEQImpl_f64_f64(
                    Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                        Local::<Value>::op_arrow(&raw const element),
                        (*d).context,
                    )),
                    8.1,
                );
                rt::check!(_cmp, V8_Fatal, c"element->NumberValue(d->context).FromJust() == 8.1");
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        array_callback_result::kContinue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test),
    pub delete: unsafe fn(*mut ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test),
    pub SetUp: unsafe fn(*mut ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test),
    pub TearDown: unsafe fn(*mut ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test),
    pub TestBody: unsafe fn(*mut ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test),
    pub Setup: unsafe fn(
        *mut ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_vtable {
        destroy: ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test::dtor,
        delete: |p0| unsafe {
            ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let result = CompileRun(
            ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_TestBody_source.p()
                as *const i8,
        );
        rt::check!(
            Value::IsBoolean(Local::<Value>::op_arrow(&raw const result))
                && !Boolean::Value(Local::<Boolean>::op_arrow(&result.v8_As_const_432_fa655::<Boolean>())),
            V8_Fatal,
            c"result->IsBoolean() && !result.As<Boolean>()->Value()"
        );
        rt::check!(
            Protectors::IsArrayIteratorLookupChainIntact(crate::src::execution::isolate::Isolate::Current()),
            V8_Fatal,
            c"internal::Protectors::IsArrayIteratorLookupChainIntact( internal::Isolate::Current())"
        );
    }
}

pub static ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_test_info_() {
    *ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a757_0a757);
        string::ctor_0(t_1.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                202,
            ),
            __Cr_unique_ptr_a757_0a757::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test>,
                >(TestFactoryImpl::<
                    ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test,
                >::internal_new_68e4b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static ArrayTest_IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell_Test_TestBody_source: rt::Const<[i8; 284]> = rt::Const::new(rt::chars(b"\n    (\"use strict\");\n    let threw = false;\n    try {\n      Object.defineProperty(Array.prototype, Symbol.iterator, {\n        writable: false,\n        configurable: false,\n        enumerable: true,\n      });\n    } catch (e) {\n      threw = e instanceof TypeError;\n    }\n    threw;\n  "));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test),
    pub delete: unsafe fn(*mut ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test),
    pub SetUp: unsafe fn(*mut ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test),
    pub TearDown: unsafe fn(*mut ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test),
    pub TestBody: unsafe fn(*mut ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test),
    pub Setup: unsafe fn(
        *mut ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_VTABLE: rt::Const<(
    rt::VTable<ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_vtable {
        destroy: ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test::dtor,
        delete: |p0| unsafe {
            ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let result =
            CompileRun(ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_TestBody_source.p()
                as *const i8);
        rt::check!(
            Value::IsBoolean(Local::<Value>::op_arrow(&raw const result))
                && !Boolean::Value(Local::<Boolean>::op_arrow(&result.v8_As_const_432_fa655::<Boolean>())),
            V8_Fatal,
            c"result->IsBoolean() && !result.As<Boolean>()->Value()"
        );
        rt::check!(
            !Protectors::IsArrayIteratorLookupChainIntact(crate::src::execution::isolate::Isolate::Current()),
            V8_Fatal,
            c"!internal::Protectors::IsArrayIteratorLookupChainIntact( internal::Isolate::Current())"
        );
    }
}

pub static ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_test_info_() {
    *ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1604_b1604);
        string::ctor_0(t_1.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratorValueChangeShouldInvalidateArrayIteratorProtectCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                226,
            ),
            __Cr_unique_ptr_1604_b1604::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test>,
                >(TestFactoryImpl::<
                    ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test,
                >::internal_new_2715c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub static ArrayTest_IteratorValueChangeShouldInvalidateArrayIteratorProtectCell_Test_TestBody_source: rt::Const<[i8; 223]> = rt::Const::new(rt::chars(b"\n    (\"use strict\");\n    let threw = false;\n    try {\n      Object.defineProperty(Array.prototype, Symbol.iterator, {\n        value: 42,\n      });\n    } catch (e) {\n      threw = e instanceof TypeError;\n    }\n    threw;\n  "));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithGC_Test {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithGC_Test_vtable {
    pub destroy: unsafe fn(*mut ArrayTest_IterateWithGC_Test),
    pub delete: unsafe fn(*mut ArrayTest_IterateWithGC_Test),
    pub SetUp: unsafe fn(*mut ArrayTest_IterateWithGC_Test),
    pub TearDown: unsafe fn(*mut ArrayTest_IterateWithGC_Test),
    pub TestBody: unsafe fn(*mut ArrayTest_IterateWithGC_Test),
    pub Setup: unsafe fn(*mut ArrayTest_IterateWithGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ArrayTest_IterateWithGC_Test_VTABLE: rt::Const<(rt::VTable<ArrayTest_IterateWithGC_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayTest_IterateWithGC_Test_vtable {
            destroy: ArrayTest_IterateWithGC_Test::dtor,
            delete: |p0| unsafe {
                ArrayTest_IterateWithGC_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ArrayTest_IterateWithGC_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ArrayTest_IterateWithGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ArrayTest_IterateWithGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).expose_gc, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        // PACKED_SMI_ELEMENTS
        // HOLEY_SMI_ELEMENTS
        // PACKED_ELEMENTS
        // HOLEY_ELEMENTS
        // PACKED_DOUBLE_ELEMENTS
        // HOLEY_DOUBLE_ELEMENTS
        // PACKED_NONEXTENSIBLE_ELEMENTS (Object and Smi)
        // HOLEY_NONEXTENSIBLE_ELEMENTS (Object and Smi)
        // PACKED_SEALED_ELEMENTS (Object and Smi)
        // HOLEY_SEALED_ELEMENTS (Object and Smi)
        // PACKED_FROZEN_ELEMENTS (Object and Smi)
        // HOLEY_FROZEN_ELEMENTS (Object and Smi)
        // DICTIONARY_ELEMENTS (Sparse array)
        // DICTIONARY_ELEMENTS (Dense array with reconfigured property)
        // Empty array (PACKED_SMI_ELEMENTS, length 0)
        rt::local!(test_cases, [ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase; 21]);
        {
            rt::temp!(t_1, [string; 3]);
            rt::temp!(t_4, [string; 3]);
            rt::temp!(t_7, [string; 3]);
            rt::temp!(t_10, [string; 3]);
            rt::temp!(t_13, [string; 3]);
            rt::temp!(t_16, [string; 3]);
            rt::temp!(t_19, [string; 3]);
            rt::temp!(t_22, [string; 3]);
            rt::temp!(t_25, [string; 3]);
            rt::temp!(t_28, [string; 3]);
            rt::temp!(t_31, [string; 3]);
            rt::temp!(t_34, [string; 3]);
            rt::temp!(t_37, [string; 3]);
            rt::temp!(t_40, [string; 3]);
            rt::temp!(t_43, [string; 3]);
            rt::temp!(t_46, [string; 3]);
            rt::temp!(t_49, [string; 3]);
            rt::temp!(t_52, [string; 3]);
            rt::temp!(t_55, [string; 2]);
            rt::temp!(t_58, [string; 3]);
            (*(test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase)).js_source =
                c"[10, 20, 30]".as_ptr();
            (*(test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase)).expected_kind =
                PACKED_SMI_ELEMENTS;
            let a_2 = t_1.p() as *mut string;
            string::ctor_0(a_2, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_2.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_2.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*(test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase)).expected_values,
                initializer_list::<string> { __begin_: t_1.live() as *const string, __size_: 3 },
            );
            let v_3 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(1);
            (*v_3).js_source = c"(() => { const a = [10, 20, 30]; delete a[1]; return a; })()".as_ptr();
            (*v_3).expected_kind = HOLEY_SMI_ELEMENTS;
            let a_5 = t_4.p() as *mut string;
            string::ctor_0(a_5, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_5.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_5.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_3).expected_values,
                initializer_list::<string> { __begin_: t_4.live() as *const string, __size_: 3 },
            );
            let v_6 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(2);
            (*v_6).js_source = c"['foo', 'bar', 'baz']".as_ptr();
            (*v_6).expected_kind = PACKED_ELEMENTS;
            let a_8 = t_7.p() as *mut string;
            string::ctor_0(a_8, c"foo".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_8.add(1), c"bar".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_8.add(2), c"baz".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_6).expected_values,
                initializer_list::<string> { __begin_: t_7.live() as *const string, __size_: 3 },
            );
            let v_9 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(3);
            (*v_9).js_source = c"(() => { const a = ['foo', 'bar', 'baz']; delete a[1]; return a; })()".as_ptr();
            (*v_9).expected_kind = HOLEY_ELEMENTS;
            let a_11 = t_10.p() as *mut string;
            string::ctor_0(a_11, c"foo".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_11.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_11.add(2), c"baz".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_9).expected_values,
                initializer_list::<string> { __begin_: t_10.live() as *const string, __size_: 3 },
            );
            let v_12 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(4);
            (*v_12).js_source = c"[1.5, 2.5, 3.5]".as_ptr();
            (*v_12).expected_kind = PACKED_DOUBLE_ELEMENTS;
            let a_14 = t_13.p() as *mut string;
            string::ctor_0(a_14, c"1.5".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_14.add(1), c"2.5".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_14.add(2), c"3.5".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_12).expected_values,
                initializer_list::<string> { __begin_: t_13.live() as *const string, __size_: 3 },
            );
            let v_15 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(5);
            (*v_15).js_source = c"(() => { const a = [1.5, 2.5, 3.5]; delete a[1]; return a; })()".as_ptr();
            (*v_15).expected_kind = HOLEY_DOUBLE_ELEMENTS;
            let a_17 = t_16.p() as *mut string;
            string::ctor_0(a_17, c"1.5".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_17.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_17.add(2), c"3.5".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_15).expected_values,
                initializer_list::<string> { __begin_: t_16.live() as *const string, __size_: 3 },
            );
            let v_18 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(6);
            (*v_18).js_source = c"Object.preventExtensions(['a', 'b', 'c'])".as_ptr();
            (*v_18).expected_kind = PACKED_NONEXTENSIBLE_ELEMENTS;
            let a_20 = t_19.p() as *mut string;
            string::ctor_0(a_20, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_20.add(1), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_20.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_18).expected_values,
                initializer_list::<string> { __begin_: t_19.live() as *const string, __size_: 3 },
            );
            let v_21 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(7);
            (*v_21).js_source = c"Object.preventExtensions([10, 20, 30])".as_ptr();
            (*v_21).expected_kind = PACKED_NONEXTENSIBLE_ELEMENTS;
            let a_23 = t_22.p() as *mut string;
            string::ctor_0(a_23, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_23.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_23.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_21).expected_values,
                initializer_list::<string> { __begin_: t_22.live() as *const string, __size_: 3 },
            );
            let v_24 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(8);
            (*v_24).js_source =
                c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.preventExtensions(a); })()".as_ptr();
            (*v_24).expected_kind = HOLEY_NONEXTENSIBLE_ELEMENTS;
            let a_26 = t_25.p() as *mut string;
            string::ctor_0(a_26, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_26.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_26.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_24).expected_values,
                initializer_list::<string> { __begin_: t_25.live() as *const string, __size_: 3 },
            );
            let v_27 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(9);
            (*v_27).js_source =
                c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.preventExtensions(a); })()".as_ptr();
            (*v_27).expected_kind = HOLEY_NONEXTENSIBLE_ELEMENTS;
            let a_29 = t_28.p() as *mut string;
            string::ctor_0(a_29, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_29.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_29.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_27).expected_values,
                initializer_list::<string> { __begin_: t_28.live() as *const string, __size_: 3 },
            );
            let v_30 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(10);
            (*v_30).js_source = c"Object.seal(['a', 'b', 'c'])".as_ptr();
            (*v_30).expected_kind = PACKED_SEALED_ELEMENTS;
            let a_32 = t_31.p() as *mut string;
            string::ctor_0(a_32, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_32.add(1), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_32.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_30).expected_values,
                initializer_list::<string> { __begin_: t_31.live() as *const string, __size_: 3 },
            );
            let v_33 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(11);
            (*v_33).js_source = c"Object.seal([10, 20, 30])".as_ptr();
            (*v_33).expected_kind = PACKED_SEALED_ELEMENTS;
            let a_35 = t_34.p() as *mut string;
            string::ctor_0(a_35, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_35.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_35.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_33).expected_values,
                initializer_list::<string> { __begin_: t_34.live() as *const string, __size_: 3 },
            );
            let v_36 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(12);
            (*v_36).js_source =
                c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.seal(a); })()".as_ptr();
            (*v_36).expected_kind = HOLEY_SEALED_ELEMENTS;
            let a_38 = t_37.p() as *mut string;
            string::ctor_0(a_38, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_38.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_38.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_36).expected_values,
                initializer_list::<string> { __begin_: t_37.live() as *const string, __size_: 3 },
            );
            let v_39 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(13);
            (*v_39).js_source = c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.seal(a); })()".as_ptr();
            (*v_39).expected_kind = HOLEY_SEALED_ELEMENTS;
            let a_41 = t_40.p() as *mut string;
            string::ctor_0(a_41, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_41.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_41.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_39).expected_values,
                initializer_list::<string> { __begin_: t_40.live() as *const string, __size_: 3 },
            );
            let v_42 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(14);
            (*v_42).js_source = c"Object.freeze(['a', 'b', 'c'])".as_ptr();
            (*v_42).expected_kind = PACKED_FROZEN_ELEMENTS;
            let a_44 = t_43.p() as *mut string;
            string::ctor_0(a_44, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_44.add(1), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_44.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_42).expected_values,
                initializer_list::<string> { __begin_: t_43.live() as *const string, __size_: 3 },
            );
            let v_45 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(15);
            (*v_45).js_source = c"Object.freeze([10, 20, 30])".as_ptr();
            (*v_45).expected_kind = PACKED_FROZEN_ELEMENTS;
            let a_47 = t_46.p() as *mut string;
            string::ctor_0(a_47, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_47.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_47.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_45).expected_values,
                initializer_list::<string> { __begin_: t_46.live() as *const string, __size_: 3 },
            );
            let v_48 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(16);
            (*v_48).js_source =
                c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.freeze(a); })()".as_ptr();
            (*v_48).expected_kind = HOLEY_FROZEN_ELEMENTS;
            let a_50 = t_49.p() as *mut string;
            string::ctor_0(a_50, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_50.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_50.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_48).expected_values,
                initializer_list::<string> { __begin_: t_49.live() as *const string, __size_: 3 },
            );
            let v_51 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(17);
            (*v_51).js_source = c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.freeze(a); })()".as_ptr();
            (*v_51).expected_kind = HOLEY_FROZEN_ELEMENTS;
            let a_53 = t_52.p() as *mut string;
            string::ctor_0(a_53, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_53.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_53.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_51).expected_values,
                initializer_list::<string> { __begin_: t_52.live() as *const string, __size_: 3 },
            );
            let v_54 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(18);
            (*v_54).js_source = c"(() => { const a = []; a[0] = 'a'; a[10000] = 'b'; return a; })()".as_ptr();
            (*v_54).expected_kind = DICTIONARY_ELEMENTS;
            let a_56 = t_55.p() as *mut string;
            string::ctor_0(a_56, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_56.add(1), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_54).expected_values,
                initializer_list::<string> { __begin_: t_55.live() as *const string, __size_: 2 },
            );
            let v_57 = (test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(19);
            (*v_57).js_source = c"(() => { const a = [10, 20, 30]; Object.defineProperty(a, '0', {value: 10, configurable: false, writable: false}); return a; })()".as_ptr();
            (*v_57).expected_kind = DICTIONARY_ELEMENTS;
            let a_59 = t_58.p() as *mut string;
            string::ctor_0(a_59, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_59.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            string::ctor_0(a_59.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                &raw mut (*v_57).expected_values,
                initializer_list::<string> { __begin_: t_58.live() as *const string, __size_: 3 },
            );
            *(test_cases as *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase).add(20) =
                ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase {
                    js_source: c"[]".as_ptr(),
                    expected_kind: PACKED_SMI_ELEMENTS,
                    expected_values: vector_string::new(),
                };
        }
        let _test_cases = rt::guard(test_cases);
        for tc in rt::each_in(test_cases) {
            let array = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                (*tc).js_source,
            )
            .v8_As_const_432_fa655::<Array>();
            rt::check!(
                Value::IsArray(Local::<Array>::op_arrow(&raw const array) as *const Value),
                V8_Fatal,
                c"array->IsArray()"
            );
            let i_array = Utils::OpenDirectHandle_Array_ptr(Local::<Array>::op_deref(&raw const array), false);
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                JSObject::GetElementsKind(
                    i_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
                ),
                (*tc).expected_kind,
            );
            rt::check!(_cmp, V8_Fatal, c"i_array->GetElementsKind() == tc.expected_kind");
            let mut data = ArrayTest_IterateWithGC_Test_TestBody_IterationData {
                isolate: WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                context: WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                visited: vector_pair_u32_string::new(),
            };
            let _data = rt::guard(&raw mut data);
            let callback =
                ArrayTest_IterateWithGC_Test_TestBody_Lambda::to_fn(&ArrayTest_IterateWithGC_Test_TestBody_Lambda {
                    _empty: 0,
                });
            rt::check!(
                Array::Iterate(
                    Local::<Array>::op_arrow(&raw const array),
                    WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::context::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                    ),
                    callback,
                    &raw mut data as *mut rt::c_void
                )
                .IsJust(),
                V8_Fatal,
                c"array->Iterate(context(), callback, &data).IsJust()"
            );
            if (*tc).expected_kind == DICTIONARY_ELEMENTS
                && vector_string::size(&raw const (*tc).expected_values) == 2
                && op_eq_i8_char_traits_i8_allocator_i8(
                    vector_string::op_index_const(&raw const (*tc).expected_values, 0),
                    c"a".as_ptr(),
                )
                && op_eq_i8_char_traits_i8_allocator_i8(
                    vector_string::op_index_const(&raw const (*tc).expected_values, 1),
                    c"b".as_ptr(),
                )
            {
                let _cmp = CmpEQImpl_usize_i32(vector_pair_u32_string::size(&raw const data.visited), 2);
                rt::check!(_cmp, V8_Fatal, c"data.visited.size() == 2");
                let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
                    (*vector_pair_u32_string::op_index(&raw mut data.visited, 0)).first,
                    0,
                );
                rt::check!(_cmp, V8_Fatal, c"data.visited[0].first == 0");
                let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
                    &raw const (*vector_pair_u32_string::op_index(&raw mut data.visited, 0)).second,
                    c"a".as_ptr(),
                );
                rt::check!(_cmp, V8_Fatal, c"data.visited[0].second == \"a\"");
                let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
                    (*vector_pair_u32_string::op_index(&raw mut data.visited, 1)).first,
                    10000,
                );
                rt::check!(_cmp, V8_Fatal, c"data.visited[1].first == 10000");
                let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
                    &raw const (*vector_pair_u32_string::op_index(&raw mut data.visited, 1)).second,
                    c"b".as_ptr(),
                );
                rt::check!(_cmp, V8_Fatal, c"data.visited[1].second == \"b\"");
            } else {
                let _cmp = CmpEQImpl_usize_usize(
                    vector_pair_u32_string::size(&raw const data.visited),
                    vector_string::size(&raw const (*tc).expected_values),
                );
                rt::check!(_cmp, V8_Fatal, c"data.visited.size() == tc.expected_values.size()");
                for i in 0..vector_string::size(&raw const (*tc).expected_values) {
                    let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                        (*vector_pair_u32_string::op_index(&raw mut data.visited, i)).first,
                        i as u32,
                    );
                    rt::check!(_cmp, V8_Fatal, c"data.visited[i].first == static_cast<uint32_t>(i)");
                    let _cmp = CmpEQImpl_string_ref_string_ref(
                        &raw const (*vector_pair_u32_string::op_index(&raw mut data.visited, i)).second,
                        vector_string::op_index_const(&raw const (*tc).expected_values, i),
                    );
                    rt::check!(_cmp, V8_Fatal, c"data.visited[i].second == tc.expected_values[i]");
                }
            }
        }
    }
}

pub static ArrayTest_IterateWithGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ArrayTest_IterateWithGC_Test_test_info_() {
    *ArrayTest_IterateWithGC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_213e);
        string::ctor_0(t_1.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IterateWithGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    248,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver_TestWithContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                248,
            ),
            unique_ptr_213e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ArrayTest_IterateWithGC_Test>>(TestFactoryImpl::<
                    ArrayTest_IterateWithGC_Test,
                >::internal_new_80fdb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ArrayTest_IterateWithGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase {
    pub js_source: *const i8,
    pub expected_kind: ElementsKind,
    pub expected_values: vector_string,
}

impl rt::Destroy for ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase) {
        ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase::dtor(this)
    }
}

impl ArrayTest_IterateWithGC_Test_TestBody_ArrayTestCase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string::__Cr_dtor_617c0(&raw mut (*this).expected_values); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithGC_Test_TestBody_IterationData {
    pub isolate: *mut Isolate,
    pub context: Local<Context>,
    pub visited: vector_pair_u32_string,
}

impl rt::Destroy for ArrayTest_IterateWithGC_Test_TestBody_IterationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayTest_IterateWithGC_Test_TestBody_IterationData) {
        ArrayTest_IterateWithGC_Test_TestBody_IterationData::dtor(this)
    }
}

impl ArrayTest_IterateWithGC_Test_TestBody_IterationData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_pair_u32_string::__Cr_dtor_94d18(&raw mut (*this).visited); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTest_IterateWithGC_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl ArrayTest_IterateWithGC_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data_ptr: *mut rt::c_void) -> Array_CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data_ptr)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> Array_CallbackResult {
        Self::__invoke(p0, rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> Array_CallbackResult> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut index: u32,
        element: Local<Value>,
        data_ptr: *mut rt::c_void,
    ) -> Array_CallbackResult {
        let d = data_ptr as *mut ArrayTest_IterateWithGC_Test_TestBody_IterationData;
        // Perform GC within the iteration callback.
        Isolate::RequestGarbageCollectionForTesting((*d).isolate, Isolate::kFullGarbageCollection);
        // Also allocate some new objects in the heap.
        let allocated_str = String_::NewFromUtf8Literal_i8_array_ref::<11, 11>(
            (*d).isolate,
            c"test_alloc".as_ptr() as *const [i8; 11],
            new_string_type::kNormal,
        );
        rt::check!(!allocated_str.base.base.IsEmpty(), V8_Fatal, c"!allocated_str.IsEmpty()");
        rt::local!(val_str, string);
        string::ctor(val_str);
        let _val_str = rt::guard(val_str);
        if Value::IsUndefined(Local::<Value>::op_arrow(&raw const element)) {
            string::op_assign_i8_ptr(val_str, c"undefined".as_ptr());
        } else if Value::IsNumber(Local::<Value>::op_arrow(&raw const element)) {
            let val = Number::Value(Local::<Number>::op_arrow(&element.v8_As_const_432_fa655::<Number>()));
            if val == rt::f64_to_isize(val) as f64 {
                {
                    rt::temp!(t_1, string);
                    to_string_isize(t_1.p(), rt::f64_to_isize(val));
                    string::__Cr_op_assign_string_ref_7549b(val_str, t_1.live());
                }
            } else {
                {
                    rt::temp!(t_2, string);
                    to_string_f64(t_2.p(), val);
                    string::__Cr_op_assign_string_ref_7549b(val_str, t_2.live());
                }
                // Strip trailing zeroes for clean comparison with "1.5", "2.5", "3.5"
                string::erase_usize(
                    val_str,
                    string::find_last_not_of(val_str, b'0' as i8, usize::MAX).wrapping_add(1),
                    usize::MAX,
                );
                if *string::back(val_str) as u8 == b'.' {
                    string::pop_back(val_str);
                }
            }
        } else if Value::IsString(Local::<Value>::op_arrow(&raw const element)) {
            rt::local!(utf8, String__Utf8Value);
            String__Utf8Value::ctor(
                utf8,
                (*d).isolate,
                Local::<Value>::new_T_373::<String_>(element.v8_As_const_432_fa655::<String_>()),
            );
            let _utf8 = rt::guard(utf8);
            string::op_assign_i8_ptr(val_str, String__Utf8Value::op_deref(utf8));
        } else {
            string::op_assign_i8_ptr(val_str, c"unknown".as_ptr());
        }
        vector_pair_u32_string::emplace_back_u32_ref_string_ref(&raw mut (*d).visited, &raw mut index, val_str);
        array_callback_result::kContinue
    }
}
