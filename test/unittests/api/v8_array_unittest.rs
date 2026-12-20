// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-array-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_container::{Array, CallbackResult};
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_function_callback::{PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{GarbageCollectionType, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{NONE, Object, READ_ONLY, SideEffectType};
use crate::include::v8_primitive::{Boolean, Name, NewStringType, Number, String, Utf8Value};
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrArrayTestIterateAccessorElementsTest, UniquePtrArrayTestIterateEarlyTerminationTest,
    UniquePtrArrayTestIterateEmptyTest, UniquePtrArrayTestIterateOneElementTest, UniquePtrArrayTestIterateWithGCTest,
    UniquePtrArrayTestIterateWithUndefinedTest,
    UniquePtrArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest,
    UniquePtrArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest, allocator, make_unique,
};
use crate::lib::string::{basic_string, eq_str};
use crate::lib::vector::{VectorStringAllocator, VectorU32PairAllocatorString};
use crate::src::api::api::{Utils, validate_callback_info_value_property_callback_info};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, cmp_eq_impl_13, cmp_eq_impl_3, cmp_eq_impl_i32, cmp_eq_impl_i32_2,
    unreachable, v8_fatal,
};
use crate::src::copies::base::logging::{cmp_eq_impl_elements_kind, cmp_eq_impl_f64};
use crate::src::execution::isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::js_objects::JSObject;
use crate::test_::common::copies::src::base::logging;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::interpreter::interpreter_tester::compile_run;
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
use crate::third_party::libc__::src::src::string::{to_string_f64, to_string_isize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateEmptyTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ArrayTestIterateEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let array = Array::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            0,
        );
        let unreachable_callback =
            ArrayTestIterateEmptyTestTestBodyClosure::to_fn(&ArrayTestIterateEmptyTestTestBodyClosure { _empty: 0 });
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                unreachable_callback,
                std::ptr::null_mut::<rt::c_void>()
            )
            .is_just(),
            c"array->Iterate(context(), unreachable_callback, nullptr).IsJust()"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrArrayTestIterateEmptyTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"IterateEmpty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_test_with_context(),
                SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    23,
                ),
                SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    23,
                ),
                UniquePtrArrayTestIterateEmptyTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ArrayTestIterateEmptyTest>>(
                        TestFactoryImplVtable::<ArrayTestIterateEmptyTest>::new_array_test_iterate_empty_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateEmptyTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateEmptyTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        unreachable!()
    }
}

impl ArrayTestIterateEmptyTest {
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
            &raw const ARRAY_TEST_ITERATE_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct ArrayTestIterateEmptyTestVtable {
    pub destroy: unsafe fn(*mut ArrayTestIterateEmptyTest),
    pub delete: unsafe fn(*mut ArrayTestIterateEmptyTest),
    pub set_up: unsafe fn(*mut ArrayTestIterateEmptyTest),
    pub tear_down: unsafe fn(*mut ArrayTestIterateEmptyTest),
    pub test_body: unsafe fn(*mut ArrayTestIterateEmptyTest),
    pub setup: unsafe fn(*mut ArrayTestIterateEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_TEST_ITERATE_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<ArrayTestIterateEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayTestIterateEmptyTestVtable {
            destroy: ArrayTestIterateEmptyTest::destroy,
            delete: |p0| unsafe {
                ArrayTestIterateEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ArrayTestIterateEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateOneElementTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ArrayTestIterateOneElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let smi_array = Array::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            0,
        );
        let double_array = Array::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            0,
        );
        let object_array = Array::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            0,
        );
        let dictionary_array = Array::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            0,
        );
        let mut data =
            ArrayTestIterateOneElementTestTestBodyData {
                sentinel: 42,
                context: WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                isolate: WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ),
                invocation_count: 0,
            };
        let smi = Local::<Value>::from_local_number(Number::make_i32(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            333,
        ));
        let index: u32 = 3;
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const smi_array) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                index,
                smi
            )),
            c"smi_array->Set(context(), kIndex, kSmi).FromJust()"
        );
        let smi_callback =
            ArrayTestIterateOneElementTestTestBodyClosure::to_fn(&ArrayTestIterateOneElementTestTestBodyClosure {
                _empty: 0,
            });
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const smi_array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                smi_callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"smi_array->Iterate(context(), smi_callback, &data).IsJust()"
        );
        let _cmp = cmp_eq_impl_13::<u32, i32>(index + 1, data.invocation_count);
        rt::check!(_cmp, v8_fatal, c"kIndex + 1 == data.invocation_count");
        let double = Local::<Value>::from_local_number(Number::make_f64(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            1.5,
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const double_array) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                index,
                double
            )),
            c"double_array->Set(context(), kIndex, kDouble).FromJust()"
        );
        let double_callback =
            ArrayTestIterateOneElementTestTestBodyClosure_2::to_fn(&ArrayTestIterateOneElementTestTestBodyClosure_2 {
                _empty: 0,
            });
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const double_array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                double_callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"double_array->Iterate(context(), double_callback, &data).IsJust()"
        );
        // An "object" in the ElementsKind sense.
        let object = Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const object_array) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                index,
                object
            )),
            c"object_array->Set(context(), kIndex, kObject).FromJust()"
        );
        let object_callback =
            ArrayTestIterateOneElementTestTestBodyClosure_3::to_fn(&ArrayTestIterateOneElementTestTestBodyClosure_3 {
                _empty: 0,
            });
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const object_array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                object_callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"object_array->Iterate(context(), object_callback, &data).IsJust()"
        );
        let zero = String::new_from_utf8_literal_with_type::<2, 2>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"0\0"),
            NewStringType::Normal,
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::define_own_property(
                Local::<Array>::arrow(&raw const dictionary_array) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Name>::from_local(zero),
                smi,
                READ_ONLY
            )),
            c"dictionary_array->DefineOwnProperty(context(), zero, kSmi, v8::ReadOnly) .FromJust()"
        );
        let dictionary_callback =
            ArrayTestIterateOneElementTestTestBodyClosure_4::to_fn(&ArrayTestIterateOneElementTestTestBodyClosure_4 {
                _empty: 0,
            });
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const dictionary_array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                dictionary_callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"dictionary_array->Iterate(context(), dictionary_callback, &data) .IsJust()"
        );
    }
}

pub static ARRAY_TEST_ITERATE_ONE_ELEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_one_element_test_test_info() {
    *ARRAY_TEST_ITERATE_ONE_ELEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrArrayTestIterateOneElementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateOneElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrArrayTestIterateOneElementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ArrayTestIterateOneElementTest>>(
                    TestFactoryImplVtable::<ArrayTestIterateOneElementTest>::new_array_test_iterate_one_element_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateOneElementTestTestBodyData {
    pub sentinel: i32,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
    pub invocation_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateOneElementTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateOneElementTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        let d = data as *mut ArrayTestIterateOneElementTestTestBodyData;
        check_eq!(42, (*d).sentinel, c"42 == d->sentinel");
        (*d).invocation_count = (*d).invocation_count.wrapping_add(1);
        if index != 3 {
            check!(Value::is_undefined(Local::<Value>::arrow(&raw const element)), c"element->IsUndefined()");
            return CallbackResult::Continue;
        }
        let _cmp = cmp_eq_impl_f64(
            333,
            Maybe::<f64>::from_just_mut(&mut Value::number_value(
                Local::<Value>::arrow(&raw const element),
                (*d).context,
            )),
        );
        rt::check!(_cmp, v8_fatal, c"333 == element->NumberValue(d->context).FromJust()");
        CallbackResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateOneElementTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl ArrayTestIterateOneElementTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        let d = data as *mut ArrayTestIterateOneElementTestTestBodyData;
        check_eq!(42, (*d).sentinel, c"42 == d->sentinel");
        if index != 3 {
            check!(Value::is_undefined(Local::<Value>::arrow(&raw const element)), c"element->IsUndefined()");
            return CallbackResult::Continue;
        }
        let _cmp = logging::cmp_eq_impl_f64(
            1.5,
            Maybe::<f64>::from_just_mut(&mut Value::number_value(
                Local::<Value>::arrow(&raw const element),
                (*d).context,
            )),
        );
        rt::check!(_cmp, v8_fatal, c"1.5 == element->NumberValue(d->context).FromJust()");
        CallbackResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateOneElementTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl ArrayTestIterateOneElementTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        let d = data as *mut ArrayTestIterateOneElementTestTestBodyData;
        check_eq!(42, (*d).sentinel, c"42 == d->sentinel");
        if index != 3 {
            check!(Value::is_undefined(Local::<Value>::arrow(&raw const element)), c"element->IsUndefined()");
            return CallbackResult::Continue;
        }
        let _cmp = cmp_eq_impl_3(3, index);
        rt::check!(_cmp, v8_fatal, c"kIndex == index");
        let str_ = MaybeLocal::<String>::to_local_checked(&mut Value::to_string(
            Local::<Value>::arrow(&raw const element),
            (*d).context,
        ));
        check_eq_2!(
            t,
            0,
            strcmp(
                c"foo".as_ptr(),
                Utf8Value::deref({
                    Utf8Value::construct(t.p(), (*d).isolate, Local::<Value>::from_local(str_));
                    t.live()
                })
            ),
            c"0 == strcmp(\"foo\", *String::Utf8Value(d->isolate, str))"
        );
        CallbackResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateOneElementTestTestBodyClosure_4 {
    pub _empty: u8,
}

impl ArrayTestIterateOneElementTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        let d = data as *mut ArrayTestIterateOneElementTestTestBodyData;
        check_eq!(42, (*d).sentinel, c"42 == d->sentinel");
        let _cmp = cmp_eq_impl_i32_2(0, index);
        rt::check!(_cmp, v8_fatal, c"0 == index");
        let _cmp = cmp_eq_impl_f64(
            333,
            Maybe::<f64>::from_just_mut(&mut Value::number_value(
                Local::<Value>::arrow(&raw const element),
                (*d).context,
            )),
        );
        rt::check!(_cmp, v8_fatal, c"333 == element->NumberValue(d->context).FromJust()");
        CallbackResult::Continue
    }
}

impl ArrayTestIterateOneElementTest {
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
            &raw const ARRAY_TEST_ITERATE_ONE_ELEMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct ArrayTestIterateOneElementTestVtable {
    pub destroy: unsafe fn(*mut ArrayTestIterateOneElementTest),
    pub delete: unsafe fn(*mut ArrayTestIterateOneElementTest),
    pub set_up: unsafe fn(*mut ArrayTestIterateOneElementTest),
    pub tear_down: unsafe fn(*mut ArrayTestIterateOneElementTest),
    pub test_body: unsafe fn(*mut ArrayTestIterateOneElementTest),
    pub setup: unsafe fn(*mut ArrayTestIterateOneElementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_TEST_ITERATE_ONE_ELEMENT_TEST_VTABLE: rt::Const<(rt::VTable<ArrayTestIterateOneElementTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayTestIterateOneElementTestVtable {
            destroy: ArrayTestIterateOneElementTest::destroy,
            delete: |p0| unsafe {
                ArrayTestIterateOneElementTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ArrayTestIterateOneElementTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn get_element(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    check!(validate_callback_info_value_property_callback_info(info), c"i::ValidateCallbackInfo(info)");
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let zero_str = String::new_from_utf8_literal_with_type::<2, 2>(isolate, rt::literal(b"0\0"), NewStringType::Normal);
    let zero_num = Local::<Value>::from_local_number(Number::make_i32(isolate, 123));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Name>::arrow(&raw const name) as *const Value,
            Isolate::get_current_context(isolate),
            Local::<Value>::from_local(zero_str)
        )),
        c"name->Equals(isolate->GetCurrentContext(), zero_str).FromJust()"
    );
    ReturnValue::<Value>::set_local::<Value>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), zero_num);
}

pub unsafe fn get_element_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    get_element(rt::same_bytes(p0), p1)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateAccessorElementsTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ArrayTestIterateAccessorElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // {set_accessor} doesn't automatically set the length.
        let array = Array::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            1,
        );
        let mut data =
            ArrayTestIterateAccessorElementsTestTestBodyData {
                sentinel: 42,
                context: WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                isolate: WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ),
            };
        let zero = String::new_from_utf8_literal_with_type::<2, 2>(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            rt::literal(b"0\0"),
            NewStringType::Normal,
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_native_data_property(
                Local::<Array>::arrow(&raw const array) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Name>::from_local(zero),
                Some(get_element_plain),
                None,
                Local::<Data>::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect
            )),
            c"array->SetNativeDataProperty(context(), zero, GetElement).FromJust()"
        );
        let callback = ArrayTestIterateAccessorElementsTestTestBodyClosure::to_fn(
            &ArrayTestIterateAccessorElementsTestTestBodyClosure { _empty: 0 },
        );
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"array->Iterate(context(), callback, &data).IsJust()"
        );
        // Callback has been called at least once.
        let _cmp = cmp_eq_impl_i32(234, data.sentinel);
        rt::check!(_cmp, v8_fatal, c"234 == data.sentinel");
    }
}

pub static ARRAY_TEST_ITERATE_ACCESSOR_ELEMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_accessor_elements_test_test_info() {
    *ARRAY_TEST_ITERATE_ACCESSOR_ELEMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrArrayTestIterateAccessorElementsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateAccessorElements".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrArrayTestIterateAccessorElementsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ArrayTestIterateAccessorElementsTest>>(TestFactoryImplVtable::<ArrayTestIterateAccessorElementsTest>::new_array_test_iterate_accessor_elements_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateAccessorElementsTestTestBodyData {
    pub sentinel: i32,
    pub context: Local<Context>,
    pub isolate: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateAccessorElementsTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateAccessorElementsTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        let d = data as *mut ArrayTestIterateAccessorElementsTestTestBodyData;
        let _cmp = cmp_eq_impl_i32_2(0, index);
        rt::check!(_cmp, v8_fatal, c"0 == index");
        let _cmp = cmp_eq_impl_f64(
            123,
            Maybe::<f64>::from_just_mut(&mut Value::number_value(
                Local::<Value>::arrow(&raw const element),
                (*d).context,
            )),
        );
        rt::check!(_cmp, v8_fatal, c"123 == element->NumberValue(d->context).FromJust()");
        (*d).sentinel = 234;
        CallbackResult::Continue
    }
}

impl ArrayTestIterateAccessorElementsTest {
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
            &raw const ARRAY_TEST_ITERATE_ACCESSOR_ELEMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct ArrayTestIterateAccessorElementsTestVtable {
    pub destroy: unsafe fn(*mut ArrayTestIterateAccessorElementsTest),
    pub delete: unsafe fn(*mut ArrayTestIterateAccessorElementsTest),
    pub set_up: unsafe fn(*mut ArrayTestIterateAccessorElementsTest),
    pub tear_down: unsafe fn(*mut ArrayTestIterateAccessorElementsTest),
    pub test_body: unsafe fn(*mut ArrayTestIterateAccessorElementsTest),
    pub setup: unsafe fn(*mut ArrayTestIterateAccessorElementsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_TEST_ITERATE_ACCESSOR_ELEMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayTestIterateAccessorElementsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTestIterateAccessorElementsTestVtable {
        destroy: ArrayTestIterateAccessorElementsTest::destroy,
        delete: |p0| unsafe {
            ArrayTestIterateAccessorElementsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayTestIterateAccessorElementsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateEarlyTerminationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ArrayTestIterateEarlyTerminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let array = Array::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            0,
        );
        let value = Local::<Value>::from_local_number(Number::make_i32(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            333,
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const array) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                0,
                value
            )),
            c"array->Set(context(), 0, kValue).FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const array) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                1,
                value
            )),
            c"array->Set(context(), 1, kValue).FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const array) as *mut Object,
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                2,
                value
            )),
            c"array->Set(context(), 2, kValue).FromJust()"
        );
        let exception_callback = ArrayTestIterateEarlyTerminationTestTestBodyClosure::to_fn(
            &ArrayTestIterateEarlyTerminationTestTestBodyClosure { _empty: 0 },
        );
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                exception_callback,
                std::ptr::null_mut::<rt::c_void>()
            )
            .is_nothing(),
            c"array->Iterate(context(), exception_callback, nullptr).IsNothing()"
        );
        let break_callback = ArrayTestIterateEarlyTerminationTestTestBodyClosure_2::to_fn(
            &ArrayTestIterateEarlyTerminationTestTestBodyClosure_2 { _empty: 0 },
        );
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                break_callback,
                std::ptr::null_mut::<rt::c_void>()
            )
            .is_just(),
            c"array->Iterate(context(), break_callback, nullptr).IsJust()"
        );
    }
}

pub static ARRAY_TEST_ITERATE_EARLY_TERMINATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_early_termination_test_test_info() {
    *ARRAY_TEST_ITERATE_EARLY_TERMINATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrArrayTestIterateEarlyTerminationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateEarlyTermination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrArrayTestIterateEarlyTerminationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ArrayTestIterateEarlyTerminationTest>>(TestFactoryImplVtable::<ArrayTestIterateEarlyTerminationTest>::new_array_test_iterate_early_termination_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateEarlyTerminationTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateEarlyTerminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        let _cmp = cmp_eq_impl_i32_2(0, index);
        rt::check!(_cmp, v8_fatal, c"0 == index");
        CallbackResult::Exception
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateEarlyTerminationTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl ArrayTestIterateEarlyTerminationTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        let _cmp = cmp_eq_impl_i32_2(0, index);
        rt::check!(_cmp, v8_fatal, c"0 == index");
        CallbackResult::Break
    }
}

impl ArrayTestIterateEarlyTerminationTest {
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
            &raw const ARRAY_TEST_ITERATE_EARLY_TERMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct ArrayTestIterateEarlyTerminationTestVtable {
    pub destroy: unsafe fn(*mut ArrayTestIterateEarlyTerminationTest),
    pub delete: unsafe fn(*mut ArrayTestIterateEarlyTerminationTest),
    pub set_up: unsafe fn(*mut ArrayTestIterateEarlyTerminationTest),
    pub tear_down: unsafe fn(*mut ArrayTestIterateEarlyTerminationTest),
    pub test_body: unsafe fn(*mut ArrayTestIterateEarlyTerminationTest),
    pub setup: unsafe fn(*mut ArrayTestIterateEarlyTerminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_TEST_ITERATE_EARLY_TERMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayTestIterateEarlyTerminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTestIterateEarlyTerminationTestVtable {
        destroy: ArrayTestIterateEarlyTerminationTest::destroy,
        delete: |p0| unsafe {
            ArrayTestIterateEarlyTerminationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayTestIterateEarlyTerminationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateWithUndefinedTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ArrayTestIterateWithUndefinedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let array = compile_run(c"(function() { return [0.2,undefined,8.1]; })()".as_ptr()).as_array();
        check!(Value::is_array(Local::<Array>::arrow(&raw const array) as *const Value), c"array->IsArray()");
        let mut data = ArrayTestIterateWithUndefinedTestTestBodyData {
            context: WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        };
        let callback = ArrayTestIterateWithUndefinedTestTestBodyClosure::to_fn(
            &ArrayTestIterateWithUndefinedTestTestBodyClosure { _empty: 0 },
        );
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const array),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"array->Iterate(context(), callback, &data).IsJust()"
        );
    }
}

pub static ARRAY_TEST_ITERATE_WITH_UNDEFINED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_with_undefined_test_test_info() {
    *ARRAY_TEST_ITERATE_WITH_UNDEFINED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrArrayTestIterateWithUndefinedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateWithUndefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                170,
            ),
            UniquePtrArrayTestIterateWithUndefinedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ArrayTestIterateWithUndefinedTest>>(TestFactoryImplVtable::<ArrayTestIterateWithUndefinedTest>::new_array_test_iterate_with_undefined_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateWithUndefinedTestTestBodyData {
    pub context: Local<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateWithUndefinedTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateWithUndefinedTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, index: u32, element: Local<Value>, data: *mut rt::c_void) -> CallbackResult {
        let d = data as *mut ArrayTestIterateWithUndefinedTestTestBodyData;
        match index {
            0 => {
                let _cmp = logging::cmp_eq_impl_f64(
                    Maybe::<f64>::from_just_mut(&mut Value::number_value(
                        Local::<Value>::arrow(&raw const element),
                        (*d).context,
                    )),
                    0.2,
                );
                rt::check!(_cmp, v8_fatal, c"element->NumberValue(d->context).FromJust() == 0.2");
            }
            1 => {
                check!(Value::is_undefined(Local::<Value>::arrow(&raw const element)), c"element->IsUndefined()");
            }
            2 => {
                let _cmp = logging::cmp_eq_impl_f64(
                    Maybe::<f64>::from_just_mut(&mut Value::number_value(
                        Local::<Value>::arrow(&raw const element),
                        (*d).context,
                    )),
                    8.1,
                );
                rt::check!(_cmp, v8_fatal, c"element->NumberValue(d->context).FromJust() == 8.1");
            }
            _ => {
                unreachable!();
            }
        }
        CallbackResult::Continue
    }
}

impl ArrayTestIterateWithUndefinedTest {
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
            &raw const ARRAY_TEST_ITERATE_WITH_UNDEFINED_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct ArrayTestIterateWithUndefinedTestVtable {
    pub destroy: unsafe fn(*mut ArrayTestIterateWithUndefinedTest),
    pub delete: unsafe fn(*mut ArrayTestIterateWithUndefinedTest),
    pub set_up: unsafe fn(*mut ArrayTestIterateWithUndefinedTest),
    pub tear_down: unsafe fn(*mut ArrayTestIterateWithUndefinedTest),
    pub test_body: unsafe fn(*mut ArrayTestIterateWithUndefinedTest),
    pub setup: unsafe fn(*mut ArrayTestIterateWithUndefinedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_TEST_ITERATE_WITH_UNDEFINED_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayTestIterateWithUndefinedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTestIterateWithUndefinedTestVtable {
        destroy: ArrayTestIterateWithUndefinedTest::destroy,
        delete: |p0| unsafe {
            ArrayTestIterateWithUndefinedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayTestIterateWithUndefinedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let result = compile_run(TEST_BODY_SOURCE.p() as *const i8);
        check!(
            Value::is_boolean(Local::<Value>::arrow(&raw const result))
                && !Boolean::value(Local::<Boolean>::arrow(&result.as_boolean())),
            c"result->IsBoolean() && !result.As<Boolean>()->Value()"
        );
        check!(
            Protectors::is_array_iterator_lookup_chain_intact(isolate::Isolate::Current()),
            c"internal::Protectors::IsArrayIteratorLookupChainIntact( internal::Isolate::Current())"
        );
    }
}

pub static ARRAY_TEST_ITERATOR_ATTRIBUTE_CHANGE_SHOULD_NOT_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterator_attribute_change_should_not_invalidate_array_iterator_protect_cell_test_test_info()
 {
    *ARRAY_TEST_ITERATOR_ATTRIBUTE_CHANGE_SHOULD_NOT_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                202,
            ),
            UniquePtrArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest,
                    >::new_array_test_iterator_attribute_change_should_not_invalidate_array_iterator_protect_cell_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SOURCE: rt::Const<[i8; 284]> = rt::Const::new(rt::chars(b"\n    (\"use strict\");\n    let threw = false;\n    try {\n      Object.defineProperty(Array.prototype, Symbol.iterator, {\n        writable: false,\n        configurable: false,\n        enumerable: true,\n      });\n    } catch (e) {\n      threw = e instanceof TypeError;\n    }\n    threw;\n  "));

impl ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const ARRAY_TEST_ITERATOR_ATTRIBUTE_CHANGE_SHOULD_NOT_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTestVtable {
    pub destroy: unsafe fn(*mut ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest),
    pub delete: unsafe fn(*mut ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest),
    pub set_up: unsafe fn(*mut ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest),
    pub tear_down: unsafe fn(*mut ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest),
    pub test_body: unsafe fn(*mut ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest),
    pub setup: unsafe fn(
        *mut ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_TEST_ITERATOR_ATTRIBUTE_CHANGE_SHOULD_NOT_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_VTABLE:
    rt::Const<(rt::VTable<ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTestVtable {
            destroy: ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest::destroy,
            delete: |p0| unsafe {
                ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let result = compile_run(
            ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_BODY_SOURCE.p()
                as *const i8,
        );
        check!(
            Value::is_boolean(Local::<Value>::arrow(&raw const result))
                && !Boolean::value(Local::<Boolean>::arrow(&result.as_boolean())),
            c"result->IsBoolean() && !result.As<Boolean>()->Value()"
        );
        check!(
            !Protectors::is_array_iterator_lookup_chain_intact(isolate::Isolate::Current()),
            c"!internal::Protectors::IsArrayIteratorLookupChainIntact( internal::Isolate::Current())"
        );
    }
}

pub static ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterator_value_change_should_invalidate_array_iterator_protect_cell_test_test_info() {
    *ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratorValueChangeShouldInvalidateArrayIteratorProtectCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                226,
            ),
            UniquePtrArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest>>(TestFactoryImplVtable::<ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest>::new_array_test_iterator_value_change_should_invalidate_array_iterator_protect_cell_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_BODY_SOURCE: rt::Const<[i8; 223]> = rt::Const::new(rt::chars(b"\n    (\"use strict\");\n    let threw = false;\n    try {\n      Object.defineProperty(Array.prototype, Symbol.iterator, {\n        value: 42,\n      });\n    } catch (e) {\n      threw = e instanceof TypeError;\n    }\n    threw;\n  "));

impl ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest {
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
            &raw const ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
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
pub struct ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTestVtable {
    pub destroy: unsafe fn(*mut ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest),
    pub delete: unsafe fn(*mut ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest),
    pub set_up: unsafe fn(*mut ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest),
    pub tear_down: unsafe fn(*mut ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest),
    pub test_body: unsafe fn(*mut ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest),
    pub setup: unsafe fn(
        *mut ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTestVtable {
        destroy: ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest::destroy,
        delete: |p0| unsafe {
            ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateWithGCTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ArrayTestIterateWithGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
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
        rt::local!(test_cases, [ArrayTestCase; 21]);
        {
            rt::temp!(t, [basic_string<i8>; 3]);
            rt::temp!(t_2, [basic_string<i8>; 3]);
            rt::temp!(t_3, [basic_string<i8>; 3]);
            rt::temp!(t_4, [basic_string<i8>; 3]);
            rt::temp!(t_5, [basic_string<i8>; 3]);
            rt::temp!(t_6, [basic_string<i8>; 3]);
            rt::temp!(t_7, [basic_string<i8>; 3]);
            rt::temp!(t_8, [basic_string<i8>; 3]);
            rt::temp!(t_9, [basic_string<i8>; 3]);
            rt::temp!(t_10, [basic_string<i8>; 3]);
            rt::temp!(t_11, [basic_string<i8>; 3]);
            rt::temp!(t_12, [basic_string<i8>; 3]);
            rt::temp!(t_13, [basic_string<i8>; 3]);
            rt::temp!(t_14, [basic_string<i8>; 3]);
            rt::temp!(t_15, [basic_string<i8>; 3]);
            rt::temp!(t_16, [basic_string<i8>; 3]);
            rt::temp!(t_17, [basic_string<i8>; 3]);
            rt::temp!(t_18, [basic_string<i8>; 3]);
            rt::temp!(t_19, [basic_string<i8>; 2]);
            rt::temp!(t_20, [basic_string<i8>; 3]);
            (*(test_cases as *mut ArrayTestCase)).js_source = c"[10, 20, 30]".as_ptr();
            (*(test_cases as *mut ArrayTestCase)).expected_kind = ElementsKind::PACKED_SMI_ELEMENTS;
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*(test_cases as *mut ArrayTestCase)).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 3 },
            );
            let v = (test_cases as *mut ArrayTestCase).add(1);
            (*v).js_source = c"(() => { const a = [10, 20, 30]; delete a[1]; return a; })()".as_ptr();
            (*v).expected_kind = ElementsKind::HOLEY_SMI_ELEMENTS;
            let a_2 = t_2.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_2, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_2.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_2.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_2.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_2 = (test_cases as *mut ArrayTestCase).add(2);
            (*v_2).js_source = c"['foo', 'bar', 'baz']".as_ptr();
            (*v_2).expected_kind = ElementsKind::PACKED_ELEMENTS;
            let a_3 = t_3.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_3, c"foo".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_3.add(1), c"bar".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_3.add(2), c"baz".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_2).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_3.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_3 = (test_cases as *mut ArrayTestCase).add(3);
            (*v_3).js_source = c"(() => { const a = ['foo', 'bar', 'baz']; delete a[1]; return a; })()".as_ptr();
            (*v_3).expected_kind = ElementsKind::HOLEY_ELEMENTS;
            let a_4 = t_4.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_4, c"foo".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_4.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_4.add(2), c"baz".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_3).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_4.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_4 = (test_cases as *mut ArrayTestCase).add(4);
            (*v_4).js_source = c"[1.5, 2.5, 3.5]".as_ptr();
            (*v_4).expected_kind = ElementsKind::PACKED_DOUBLE_ELEMENTS;
            let a_5 = t_5.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_5, c"1.5".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_5.add(1), c"2.5".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_5.add(2), c"3.5".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_4).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_5.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_5 = (test_cases as *mut ArrayTestCase).add(5);
            (*v_5).js_source = c"(() => { const a = [1.5, 2.5, 3.5]; delete a[1]; return a; })()".as_ptr();
            (*v_5).expected_kind = ElementsKind::HOLEY_DOUBLE_ELEMENTS;
            let a_6 = t_6.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_6, c"1.5".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_6.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_6.add(2), c"3.5".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_5).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_6.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_6 = (test_cases as *mut ArrayTestCase).add(6);
            (*v_6).js_source = c"Object.preventExtensions(['a', 'b', 'c'])".as_ptr();
            (*v_6).expected_kind = ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS;
            let a_7 = t_7.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_7, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_7.add(1), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_7.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_6).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_7.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_7 = (test_cases as *mut ArrayTestCase).add(7);
            (*v_7).js_source = c"Object.preventExtensions([10, 20, 30])".as_ptr();
            (*v_7).expected_kind = ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS;
            let a_8 = t_8.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_8, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_8.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_8.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_7).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_8.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_8 = (test_cases as *mut ArrayTestCase).add(8);
            (*v_8).js_source =
                c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.preventExtensions(a); })()".as_ptr();
            (*v_8).expected_kind = ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS;
            let a_9 = t_9.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_9, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_9.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_9.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_8).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_9.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_9 = (test_cases as *mut ArrayTestCase).add(9);
            (*v_9).js_source =
                c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.preventExtensions(a); })()".as_ptr();
            (*v_9).expected_kind = ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS;
            let a_10 = t_10.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_10, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_10.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_10.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_9).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_10.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_10 = (test_cases as *mut ArrayTestCase).add(10);
            (*v_10).js_source = c"Object.seal(['a', 'b', 'c'])".as_ptr();
            (*v_10).expected_kind = ElementsKind::PACKED_SEALED_ELEMENTS;
            let a_11 = t_11.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_11, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_11.add(1), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_11.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_10).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_11.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_11 = (test_cases as *mut ArrayTestCase).add(11);
            (*v_11).js_source = c"Object.seal([10, 20, 30])".as_ptr();
            (*v_11).expected_kind = ElementsKind::PACKED_SEALED_ELEMENTS;
            let a_12 = t_12.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_12, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_12.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_12.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_11).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_12.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_12 = (test_cases as *mut ArrayTestCase).add(12);
            (*v_12).js_source =
                c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.seal(a); })()".as_ptr();
            (*v_12).expected_kind = ElementsKind::HOLEY_SEALED_ELEMENTS;
            let a_13 = t_13.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_13, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_13.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_13.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_12).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_13.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_13 = (test_cases as *mut ArrayTestCase).add(13);
            (*v_13).js_source = c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.seal(a); })()".as_ptr();
            (*v_13).expected_kind = ElementsKind::HOLEY_SEALED_ELEMENTS;
            let a_14 = t_14.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_14, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_14.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_14.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_13).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_14.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_14 = (test_cases as *mut ArrayTestCase).add(14);
            (*v_14).js_source = c"Object.freeze(['a', 'b', 'c'])".as_ptr();
            (*v_14).expected_kind = ElementsKind::PACKED_FROZEN_ELEMENTS;
            let a_15 = t_15.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_15, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_15.add(1), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_15.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_14).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_15.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_15 = (test_cases as *mut ArrayTestCase).add(15);
            (*v_15).js_source = c"Object.freeze([10, 20, 30])".as_ptr();
            (*v_15).expected_kind = ElementsKind::PACKED_FROZEN_ELEMENTS;
            let a_16 = t_16.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_16, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_16.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_16.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_15).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_16.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_16 = (test_cases as *mut ArrayTestCase).add(16);
            (*v_16).js_source =
                c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.freeze(a); })()".as_ptr();
            (*v_16).expected_kind = ElementsKind::HOLEY_FROZEN_ELEMENTS;
            let a_17 = t_17.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_17, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_17.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_17.add(2), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_16).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_17.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_17 = (test_cases as *mut ArrayTestCase).add(17);
            (*v_17).js_source = c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.freeze(a); })()".as_ptr();
            (*v_17).expected_kind = ElementsKind::HOLEY_FROZEN_ELEMENTS;
            let a_18 = t_18.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_18, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_18.add(1), c"undefined".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_18.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_17).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_18.live() as *const basic_string<i8>, __size: 3 },
            );
            let v_18 = (test_cases as *mut ArrayTestCase).add(18);
            (*v_18).js_source = c"(() => { const a = []; a[0] = 'a'; a[10000] = 'b'; return a; })()".as_ptr();
            (*v_18).expected_kind = ElementsKind::DICTIONARY_ELEMENTS;
            let a_19 = t_19.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_19, c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_19.add(1), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_18).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_19.live() as *const basic_string<i8>, __size: 2 },
            );
            let v_19 = (test_cases as *mut ArrayTestCase).add(19);
            (*v_19).js_source = c"(() => { const a = [10, 20, 30]; Object.defineProperty(a, '0', {value: 10, configurable: false, writable: false}); return a; })()".as_ptr();
            (*v_19).expected_kind = ElementsKind::DICTIONARY_ELEMENTS;
            let a_20 = t_20.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a_20, c"10".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_20.add(1), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a_20.add(2), c"30".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                &raw mut (*v_19).expected_values,
                initializer_list::<basic_string<i8>> { __begin: t_20.live() as *const basic_string<i8>, __size: 3 },
            );
            *(test_cases as *mut ArrayTestCase).add(20) = ArrayTestCase {
                js_source: c"[]".as_ptr(),
                expected_kind: ElementsKind::PACKED_SMI_ELEMENTS,
                expected_values: VectorStringAllocator::new(),
            };
        }
        let _test_cases = rt::guard(test_cases);
        for tc in rt::each_in(test_cases) {
            let array = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, (*tc).js_source).as_array();
            check!(Value::is_array(Local::<Array>::arrow(&raw const array) as *const Value), c"array->IsArray()");
            let i_array = Utils::open_direct_handle_array(Local::<Array>::deref(&raw const array));
            let _cmp = cmp_eq_impl_elements_kind(
                JSObject::get_elements_kind(i_array.arrow().arrow().arrow() as *const JSObject),
                (*tc).expected_kind,
            );
            rt::check!(_cmp, v8_fatal, c"i_array->GetElementsKind() == tc.expected_kind");
            rt::scoped!(
                IterationData,
                data = IterationData {
                    isolate: WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ),
                    context: WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    visited: VectorU32PairAllocatorString::new()
                }
            );
            let callback =
                ArrayTestIterateWithGCTestTestBodyClosure::to_fn(&ArrayTestIterateWithGCTestTestBodyClosure {
                    _empty: 0,
                });
            check!(
                Array::iterate(
                    Local::<Array>::arrow(&raw const array),
                    WithContextMixinVtable::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::context(
                        this as *const WithContextMixinVtable<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    ),
                    callback,
                    &raw mut data as *mut rt::c_void
                )
                .is_just(),
                c"array->Iterate(context(), callback, &data).IsJust()"
            );
            if matches!((*tc).expected_kind, ElementsKind::DICTIONARY_ELEMENTS)
                && VectorStringAllocator::size(&raw const (*tc).expected_values) == 2
                && eq_str(VectorStringAllocator::index_const(&raw const (*tc).expected_values, 0), c"a".as_ptr())
                && eq_str(VectorStringAllocator::index_const(&raw const (*tc).expected_values, 1), c"b".as_ptr())
            {
                let _cmp = cmp_eq_impl_13::<usize, i32>(VectorU32PairAllocatorString::size(&raw const data.visited), 2);
                rt::check!(_cmp, v8_fatal, c"data.visited.size() == 2");
                let _cmp = cmp_eq_impl_13::<u32, i32>(
                    (*VectorU32PairAllocatorString::index(&raw mut data.visited, 0)).first,
                    0,
                );
                rt::check!(_cmp, v8_fatal, c"data.visited[0].first == 0");
                let _cmp = cmp_eq_impl_string_2(
                    &raw const (*VectorU32PairAllocatorString::index(&raw mut data.visited, 0)).second,
                    c"a".as_ptr(),
                );
                rt::check!(_cmp, v8_fatal, c"data.visited[0].second == \"a\"");
                let _cmp = cmp_eq_impl_13::<u32, i32>(
                    (*VectorU32PairAllocatorString::index(&raw mut data.visited, 1)).first,
                    10000,
                );
                rt::check!(_cmp, v8_fatal, c"data.visited[1].first == 10000");
                let _cmp = cmp_eq_impl_string_2(
                    &raw const (*VectorU32PairAllocatorString::index(&raw mut data.visited, 1)).second,
                    c"b".as_ptr(),
                );
                rt::check!(_cmp, v8_fatal, c"data.visited[1].second == \"b\"");
            } else {
                check_eq_3!(
                    VectorU32PairAllocatorString::size(&raw const data.visited),
                    VectorStringAllocator::size(&raw const (*tc).expected_values),
                    c"data.visited.size() == tc.expected_values.size()"
                );
                for i in 0..VectorStringAllocator::size(&raw const (*tc).expected_values) {
                    check_eq_2!(
                        (*VectorU32PairAllocatorString::index(&raw mut data.visited, i)).first,
                        i as u32,
                        c"data.visited[i].first == static_cast<uint32_t>(i)"
                    );
                    let _cmp = crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2(
                        &raw const (*VectorU32PairAllocatorString::index(&raw mut data.visited, i)).second,
                        VectorStringAllocator::index_const(&raw const (*tc).expected_values, i),
                    );
                    rt::check!(_cmp, v8_fatal, c"data.visited[i].second == tc.expected_values[i]");
                }
            }
        }
    }
}

pub static ARRAY_TEST_ITERATE_WITH_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_with_gc_test_test_info() {
    *ARRAY_TEST_ITERATE_WITH_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrArrayTestIterateWithGCTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterateWithGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrArrayTestIterateWithGCTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ArrayTestIterateWithGCTest>>(
                    TestFactoryImplVtable::<ArrayTestIterateWithGCTest>::new_array_test_iterate_with_gc_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestCase {
    pub js_source: *const i8,
    pub expected_kind: ElementsKind,
    pub expected_values: VectorStringAllocator,
}

impl ArrayTestCase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStringAllocator::destroy_2(&raw mut (*this).expected_values); }
}

impl rt::Destroy for ArrayTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayTestCase) { ArrayTestCase::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationData {
    pub isolate: *mut Isolate,
    pub context: Local<Context>,
    pub visited: VectorU32PairAllocatorString,
}

impl IterationData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorU32PairAllocatorString::destroy_2(&raw mut (*this).visited); }
}

impl rt::Destroy for IterationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterationData) { IterationData::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateWithGCTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateWithGCTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data_ptr: *mut rt::c_void) -> CallbackResult {
        Self::call(std::ptr::null::<Self>(), index, element, data_ptr)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), p2) as i32
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        mut index: u32,
        element: Local<Value>,
        data_ptr: *mut rt::c_void,
    ) -> CallbackResult {
        let d = data_ptr as *mut IterationData;
        // Perform GC within the iteration callback.
        Isolate::request_garbage_collection_for_testing((*d).isolate, GarbageCollectionType::FullGarbageCollection);
        // Also allocate some new objects in the heap.
        let allocated_str = String::new_from_utf8_literal_with_type::<11, 11>(
            (*d).isolate,
            rt::literal(b"test_alloc\0"),
            NewStringType::Normal,
        );
        check!(!allocated_str.base.base.is_empty(), c"!allocated_str.IsEmpty()");
        rt::object!(basic_string<i8>, val_str = <basic_string<i8>>::construct());
        if Value::is_undefined(Local::<Value>::arrow(&raw const element)) {
            <basic_string<i8>>::assign_str_2(val_str, c"undefined".as_ptr());
        } else if Value::is_number(Local::<Value>::arrow(&raw const element)) {
            let val = Number::value(Local::<Number>::arrow(&element.as_number()));
            if val == rt::f64_to_isize(val) as f64 {
                {
                    rt::temp!(t, basic_string<i8>);
                    to_string_isize(t.p(), rt::f64_to_isize(val));
                    <basic_string<i8>>::assign_move(val_str, t.live());
                }
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    to_string_f64(t.p(), val);
                    <basic_string<i8>>::assign_move(val_str, t.live());
                }
                // Strip trailing zeroes for clean comparison with "1.5", "2.5", "3.5"
                <basic_string<i8>>::erase_usize(
                    val_str,
                    <basic_string<i8>>::find_last_not_of(val_str, b'0' as i8, usize::MAX).wrapping_add(1),
                    usize::MAX,
                );
                if *<basic_string<i8>>::back(val_str) as u8 == b'.' {
                    <basic_string<i8>>::pop_back(val_str);
                }
            }
        } else if Value::is_string(Local::<Value>::arrow(&raw const element)) {
            rt::object!(utf8 = Utf8Value::construct((*d).isolate, Local::<Value>::from_local(element.as_string())));
            <basic_string<i8>>::assign_str_2(val_str, Utf8Value::deref(utf8));
        } else {
            <basic_string<i8>>::assign_str_2(val_str, c"unknown".as_ptr());
        }
        VectorU32PairAllocatorString::emplace_back_24::<u32, *mut basic_string<i8>, *mut u32, *mut basic_string<i8>>(
            &raw mut (*d).visited,
            &raw mut index,
            val_str,
        );
        CallbackResult::Continue
    }
}

impl ArrayTestIterateWithGCTest {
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
            &raw const ARRAY_TEST_ITERATE_WITH_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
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
pub struct ArrayTestIterateWithGCTestVtable {
    pub destroy: unsafe fn(*mut ArrayTestIterateWithGCTest),
    pub delete: unsafe fn(*mut ArrayTestIterateWithGCTest),
    pub set_up: unsafe fn(*mut ArrayTestIterateWithGCTest),
    pub tear_down: unsafe fn(*mut ArrayTestIterateWithGCTest),
    pub test_body: unsafe fn(*mut ArrayTestIterateWithGCTest),
    pub setup: unsafe fn(*mut ArrayTestIterateWithGCTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ARRAY_TEST_ITERATE_WITH_GC_TEST_VTABLE: rt::Const<(rt::VTable<ArrayTestIterateWithGCTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayTestIterateWithGCTestVtable {
            destroy: ArrayTestIterateWithGCTest::destroy,
            delete: |p0| unsafe {
                ArrayTestIterateWithGCTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ArrayTestIterateWithGCTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
