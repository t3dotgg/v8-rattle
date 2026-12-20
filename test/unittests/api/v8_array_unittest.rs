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
use crate::lib::string::{eq_str, string};
use crate::lib::vector::{VectorU32PairString, vector};
use crate::src::api::api::{Utils, validate_callback_info_value_property_callback_info};
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, cmp_eq_impl_8, cmp_eq_impl_i32, cmp_eq_impl_i32_2, cmp_eq_impl_i32_lhs,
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
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::{to_string_f64, to_string_isize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateEmptyTest {
    pub base: TestWithContext,
}

impl ArrayTestIterateEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let array = Array::make(TestWithIsolate::isolate(this as *const TestWithIsolate), 0);
        let unreachable_callback =
            ArrayTestIterateEmptyTestTestBodyClosure::to_fn(&ArrayTestIterateEmptyTestTestBodyClosure { _empty: 0 });
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const array),
                TestWithContext::context(this as *const TestWithContext),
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
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IterateEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                23,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrArrayTestIterateEmptyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ArrayTestIterateEmptyTest>,
                    UniquePtrArrayTestIterateEmptyTest,
                >(
                    TestFactoryImpl::<ArrayTestIterateEmptyTest>::new_array_test_iterate_empty_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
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
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_TEST_ITERATE_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl ArrayTestIterateOneElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let smi_array = Array::make(TestWithIsolate::isolate(this as *const TestWithIsolate), 0);
        let double_array = Array::make(TestWithIsolate::isolate(this as *const TestWithIsolate), 0);
        let object_array = Array::make(TestWithIsolate::isolate(this as *const TestWithIsolate), 0);
        let dictionary_array = Array::make(TestWithIsolate::isolate(this as *const TestWithIsolate), 0);
        let mut data = ArrayTestIterateOneElementTestTestBodyData {
            sentinel: 42,
            context: TestWithContext::context(this as *const TestWithContext),
            isolate: TestWithIsolate::isolate(this as *const TestWithIsolate),
            invocation_count: 0,
        };
        let smi = Local::<Value>::from_local_number(Number::make_i32(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            333,
        ));
        let index: u32 = 3;
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const smi_array) as *mut Object,
                TestWithContext::context(this as *const TestWithContext),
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
                TestWithContext::context(this as *const TestWithContext),
                smi_callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"smi_array->Iterate(context(), smi_callback, &data).IsJust()"
        );
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(index + 1, data.invocation_count);
        rt::check!(_cmp, v8_fatal, c"kIndex + 1 == data.invocation_count");
        let double = Local::<Value>::from_local_number(Number::make_f64(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            1.5,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const double_array) as *mut Object,
                TestWithContext::context(this as *const TestWithContext),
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
                TestWithContext::context(this as *const TestWithContext),
                double_callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"double_array->Iterate(context(), double_callback, &data).IsJust()"
        );
        // An "object" in the ElementsKind sense.
        let object = Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            rt::literal(b"foo\0"),
            NewStringType::Normal,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const object_array) as *mut Object,
                TestWithContext::context(this as *const TestWithContext),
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
                TestWithContext::context(this as *const TestWithContext),
                object_callback,
                &raw mut data as *mut rt::c_void
            )
            .is_just(),
            c"object_array->Iterate(context(), object_callback, &data).IsJust()"
        );
        let zero = String::new_from_utf8_literal_with_type::<2, 2>(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            rt::literal(b"0\0"),
            NewStringType::Normal,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Object::define_own_property(
                Local::<Array>::arrow(&raw const dictionary_array) as *mut Object,
                TestWithContext::context(this as *const TestWithContext),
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
                TestWithContext::context(this as *const TestWithContext),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IterateOneElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                33,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrArrayTestIterateOneElementTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ArrayTestIterateOneElementTest>,
                    UniquePtrArrayTestIterateOneElementTest,
                >(
                    TestFactoryImpl::<ArrayTestIterateOneElementTest>::new_array_test_iterate_one_element_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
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
            Maybe::<f64>::from_just_move(&mut Value::number_value(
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
            Maybe::<f64>::from_just_move(&mut Value::number_value(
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
        let _cmp = cmp_eq_impl_8(3, index);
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
                Utf8Value::deref_mut({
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
            Maybe::<f64>::from_just_move(&mut Value::number_value(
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
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_TEST_ITERATE_ONE_ELEMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
    pub base: TestWithContext,
}

impl ArrayTestIterateAccessorElementsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        // {set_accessor} doesn't automatically set the length.
        let array = Array::make(TestWithIsolate::isolate(this as *const TestWithIsolate), 1);
        let mut data = ArrayTestIterateAccessorElementsTestTestBodyData {
            sentinel: 42,
            context: TestWithContext::context(this as *const TestWithContext),
            isolate: TestWithIsolate::isolate(this as *const TestWithIsolate),
        };
        let zero = String::new_from_utf8_literal_with_type::<2, 2>(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            rt::literal(b"0\0"),
            NewStringType::Normal,
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_native_data_property(
                Local::<Array>::arrow(&raw const array) as *mut Object,
                TestWithContext::context(this as *const TestWithContext),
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
                TestWithContext::context(this as *const TestWithContext),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IterateAccessorElements".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 123)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), 123), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), 123), UniquePtrArrayTestIterateAccessorElementsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayTestIterateAccessorElementsTest>, UniquePtrArrayTestIterateAccessorElementsTest>(TestFactoryImpl::<ArrayTestIterateAccessorElementsTest>::new_array_test_iterate_accessor_elements_test())).0) as *mut TestFactoryBase)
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
            Maybe::<f64>::from_just_move(&mut Value::number_value(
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
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_TEST_ITERATE_ACCESSOR_ELEMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl ArrayTestIterateEarlyTerminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let array = Array::make(TestWithIsolate::isolate(this as *const TestWithIsolate), 0);
        let value = Local::<Value>::from_local_number(Number::make_i32(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            333,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const array) as *mut Object,
                TestWithContext::context(this as *const TestWithContext),
                0,
                value
            )),
            c"array->Set(context(), 0, kValue).FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const array) as *mut Object,
                TestWithContext::context(this as *const TestWithContext),
                1,
                value
            )),
            c"array->Set(context(), 1, kValue).FromJust()"
        );
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const array) as *mut Object,
                TestWithContext::context(this as *const TestWithContext),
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
                TestWithContext::context(this as *const TestWithContext),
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
                TestWithContext::context(this as *const TestWithContext),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IterateEarlyTermination".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 147)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), 147), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), 147), UniquePtrArrayTestIterateEarlyTerminationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayTestIterateEarlyTerminationTest>, UniquePtrArrayTestIterateEarlyTerminationTest>(TestFactoryImpl::<ArrayTestIterateEarlyTerminationTest>::new_array_test_iterate_early_termination_test())).0) as *mut TestFactoryBase)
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
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_TEST_ITERATE_EARLY_TERMINATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl ArrayTestIterateWithUndefinedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let array = compile_run(c"(function() { return [0.2,undefined,8.1]; })()".as_ptr()).as_array();
        check!(Value::is_array(Local::<Array>::arrow(&raw const array) as *const Value), c"array->IsArray()");
        let mut data = ArrayTestIterateWithUndefinedTestTestBodyData {
            context: TestWithContext::context(this as *const TestWithContext),
        };
        let callback = ArrayTestIterateWithUndefinedTestTestBodyClosure::to_fn(
            &ArrayTestIterateWithUndefinedTestTestBodyClosure { _empty: 0 },
        );
        check!(
            Array::iterate(
                Local::<Array>::arrow(&raw const array),
                TestWithContext::context(this as *const TestWithContext),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IterateWithUndefined".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                170,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                170,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                170,
            ),
            UniquePtrArrayTestIterateWithUndefinedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ArrayTestIterateWithUndefinedTest>,
                    UniquePtrArrayTestIterateWithUndefinedTest,
                >(
                    TestFactoryImpl::<ArrayTestIterateWithUndefinedTest>::new_array_test_iterate_with_undefined_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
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
                    Maybe::<f64>::from_just_move(&mut Value::number_value(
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
                    Maybe::<f64>::from_just_move(&mut Value::number_value(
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
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_TEST_ITERATE_WITH_UNDEFINED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 202)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), 202), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), 202), UniquePtrArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest>, UniquePtrArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest>(TestFactoryImpl::<ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest>::new_array_test_iterator_attribute_change_should_not_invalidate_array_iterator_protect_cell_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_SOURCE: rt::Const<[i8; 284]> = rt::Const::new(rt::chars(b"\n    (\"use strict\");\n    let threw = false;\n    try {\n      Object.defineProperty(Array.prototype, Symbol.iterator, {\n        writable: false,\n        configurable: false,\n        enumerable: true,\n      });\n    } catch (e) {\n      threw = e instanceof TypeError;\n    }\n    threw;\n  "));

impl ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(
            ARRAY_TEST_ITERATOR_ATTRIBUTE_CHANGE_SHOULD_NOT_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IteratorValueChangeShouldInvalidateArrayIteratorProtectCell".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 226)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), 226), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(), 226), UniquePtrArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest>, UniquePtrArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest>(TestFactoryImpl::<ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest>::new_array_test_iterator_value_change_should_invalidate_array_iterator_protect_cell_test())).0) as *mut TestFactoryBase)
    };
}

pub static ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_BODY_SOURCE: rt::Const<[i8; 223]> = rt::Const::new(rt::chars(b"\n    (\"use strict\");\n    let threw = false;\n    try {\n      Object.defineProperty(Array.prototype, Symbol.iterator, {\n        value: 42,\n      });\n    } catch (e) {\n      threw = e instanceof TypeError;\n    }\n    threw;\n  "));

impl ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            rt::table!(ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
    pub base: TestWithContext,
}

impl ArrayTestIterateWithGCTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).expose_gc, true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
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
            rt::temp!(t, [string; 3]);
            rt::temp!(t_2, [string; 3]);
            rt::temp!(t_3, [string; 3]);
            rt::temp!(t_4, [string; 3]);
            rt::temp!(t_5, [string; 3]);
            rt::temp!(t_6, [string; 3]);
            rt::temp!(t_7, [string; 3]);
            rt::temp!(t_8, [string; 3]);
            rt::temp!(t_9, [string; 3]);
            rt::temp!(t_10, [string; 3]);
            rt::temp!(t_11, [string; 3]);
            rt::temp!(t_12, [string; 3]);
            rt::temp!(t_13, [string; 3]);
            rt::temp!(t_14, [string; 3]);
            rt::temp!(t_15, [string; 3]);
            rt::temp!(t_16, [string; 3]);
            rt::temp!(t_17, [string; 3]);
            rt::temp!(t_18, [string; 3]);
            rt::temp!(t_19, [string; 2]);
            rt::temp!(t_20, [string; 3]);
            *(test_cases as *mut ArrayTestCase) = ArrayTestCase {
                js_source: c"[10, 20, 30]".as_ptr(),
                expected_kind: ElementsKind::PACKED_SMI_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t.p() = [
                            string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"20".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(1) = ArrayTestCase {
                js_source: c"(() => { const a = [10, 20, 30]; delete a[1]; return a; })()".as_ptr(),
                expected_kind: ElementsKind::HOLEY_SMI_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_2.p() = [
                            string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_2.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(2) = ArrayTestCase {
                js_source: c"['foo', 'bar', 'baz']".as_ptr(),
                expected_kind: ElementsKind::PACKED_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_3.p() = [
                            string::with_s(c"foo".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"bar".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"baz".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_3.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(3) = ArrayTestCase {
                js_source: c"(() => { const a = ['foo', 'bar', 'baz']; delete a[1]; return a; })()".as_ptr(),
                expected_kind: ElementsKind::HOLEY_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_4.p() = [
                            string::with_s(c"foo".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"baz".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_4.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(4) = ArrayTestCase {
                js_source: c"[1.5, 2.5, 3.5]".as_ptr(),
                expected_kind: ElementsKind::PACKED_DOUBLE_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_5.p() = [
                            string::with_s(c"1.5".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"2.5".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"3.5".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_5.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(5) = ArrayTestCase {
                js_source: c"(() => { const a = [1.5, 2.5, 3.5]; delete a[1]; return a; })()".as_ptr(),
                expected_kind: ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_6.p() = [
                            string::with_s(c"1.5".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"3.5".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_6.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(6) = ArrayTestCase {
                js_source: c"Object.preventExtensions(['a', 'b', 'c'])".as_ptr(),
                expected_kind: ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_7.p() = [
                            string::with_s(c"a".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"b".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"c".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_7.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(7) = ArrayTestCase {
                js_source: c"Object.preventExtensions([10, 20, 30])".as_ptr(),
                expected_kind: ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_8.p() = [
                            string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"20".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_8.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(8) = ArrayTestCase {
                js_source: c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.preventExtensions(a); })()"
                    .as_ptr(),
                expected_kind: ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_9.p() = [
                            string::with_s(c"a".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"c".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_9.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(9) = ArrayTestCase {
                js_source: c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.preventExtensions(a); })()"
                    .as_ptr(),
                expected_kind: ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_10.p() = [
                            string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_10.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(10) = ArrayTestCase {
                js_source: c"Object.seal(['a', 'b', 'c'])".as_ptr(),
                expected_kind: ElementsKind::PACKED_SEALED_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_11.p() = [
                            string::with_s(c"a".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"b".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"c".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_11.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(11) = ArrayTestCase {
                js_source: c"Object.seal([10, 20, 30])".as_ptr(),
                expected_kind: ElementsKind::PACKED_SEALED_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_12.p() = [
                            string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"20".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_12.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(12) = ArrayTestCase {
                js_source: c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.seal(a); })()".as_ptr(),
                expected_kind: ElementsKind::HOLEY_SEALED_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_13.p() = [
                            string::with_s(c"a".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"c".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_13.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(13) = ArrayTestCase {
                js_source: c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.seal(a); })()".as_ptr(),
                expected_kind: ElementsKind::HOLEY_SEALED_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_14.p() = [
                            string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_14.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(14) = ArrayTestCase {
                js_source: c"Object.freeze(['a', 'b', 'c'])".as_ptr(),
                expected_kind: ElementsKind::PACKED_FROZEN_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_15.p() = [
                            string::with_s(c"a".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"b".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"c".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_15.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(15) = ArrayTestCase {
                js_source: c"Object.freeze([10, 20, 30])".as_ptr(),
                expected_kind: ElementsKind::PACKED_FROZEN_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_16.p() = [
                            string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"20".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_16.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(16) = ArrayTestCase {
                js_source: c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.freeze(a); })()".as_ptr(),
                expected_kind: ElementsKind::HOLEY_FROZEN_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_17.p() = [
                            string::with_s(c"a".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"c".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_17.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(17) = ArrayTestCase {
                js_source: c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.freeze(a); })()".as_ptr(),
                expected_kind: ElementsKind::HOLEY_FROZEN_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_18.p() = [
                            string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"undefined".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_18.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(18) = ArrayTestCase {
                js_source: c"(() => { const a = []; a[0] = 'a'; a[10000] = 'b'; return a; })()".as_ptr(),
                expected_kind: ElementsKind::DICTIONARY_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of({
                        *t_19.p() = [
                            string::with_s(c"a".as_ptr(), rt::zeroed!(allocator<i8>)),
                            string::with_s(c"b".as_ptr(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_19.live()
                    }),
                ),
            };
            *(test_cases as *mut ArrayTestCase).add(19) = ArrayTestCase { js_source: c"(() => { const a = [10, 20, 30]; Object.defineProperty(a, '0', {value: 10, configurable: false, writable: false}); return a; })()".as_ptr(), expected_kind: ElementsKind::DICTIONARY_ELEMENTS, expected_values: vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of({
                *t_20.p() = [string::with_s(c"10".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"20".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"30".as_ptr(), rt::zeroed!(allocator<i8>))];
                t_20.live()
            })) };
            *(test_cases as *mut ArrayTestCase).add(20) = ArrayTestCase {
                js_source: c"[]".as_ptr(),
                expected_kind: ElementsKind::PACKED_SMI_ELEMENTS,
                expected_values: vector::<string, allocator<string>>::new(),
            };
        }
        let _test_cases = rt::guard(test_cases);
        for tc in rt::each_in(test_cases) {
            let array = TestWithIsolate::run_js(this as *mut TestWithIsolate, (*tc).js_source).as_array();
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
                    isolate: TestWithIsolate::isolate(this as *const TestWithIsolate),
                    context: TestWithContext::context(this as *const TestWithContext),
                    visited: VectorU32PairString::new()
                }
            );
            let callback =
                ArrayTestIterateWithGCTestTestBodyClosure::to_fn(&ArrayTestIterateWithGCTestTestBodyClosure {
                    _empty: 0,
                });
            check!(
                Array::iterate(
                    Local::<Array>::arrow(&raw const array),
                    TestWithContext::context(this as *const TestWithContext),
                    callback,
                    &raw mut data as *mut rt::c_void
                )
                .is_just(),
                c"array->Iterate(context(), callback, &data).IsJust()"
            );
            if matches!((*tc).expected_kind, ElementsKind::DICTIONARY_ELEMENTS)
                && vector::<string, allocator<string>>::size(&raw const (*tc).expected_values) == 2
                && eq_str(
                    vector::<string, allocator<string>>::index(&raw const (*tc).expected_values, 0),
                    c"a".as_ptr(),
                )
                && eq_str(
                    vector::<string, allocator<string>>::index(&raw const (*tc).expected_values, 1),
                    c"b".as_ptr(),
                )
            {
                let _cmp = cmp_eq_impl_i32_lhs::<usize>(VectorU32PairString::size(&raw const data.visited), 2);
                rt::check!(_cmp, v8_fatal, c"data.visited.size() == 2");
                let _cmp =
                    cmp_eq_impl_i32_lhs::<u32>((*VectorU32PairString::index_mut(&raw mut data.visited, 0)).first, 0);
                rt::check!(_cmp, v8_fatal, c"data.visited[0].first == 0");
                let _cmp = cmp_eq_impl_string_2(
                    &raw const (*VectorU32PairString::index_mut(&raw mut data.visited, 0)).second,
                    c"a".as_ptr(),
                );
                rt::check!(_cmp, v8_fatal, c"data.visited[0].second == \"a\"");
                let _cmp = cmp_eq_impl_i32_lhs::<u32>(
                    (*VectorU32PairString::index_mut(&raw mut data.visited, 1)).first,
                    10000,
                );
                rt::check!(_cmp, v8_fatal, c"data.visited[1].first == 10000");
                let _cmp = cmp_eq_impl_string_2(
                    &raw const (*VectorU32PairString::index_mut(&raw mut data.visited, 1)).second,
                    c"b".as_ptr(),
                );
                rt::check!(_cmp, v8_fatal, c"data.visited[1].second == \"b\"");
            } else {
                check_eq_3!(
                    VectorU32PairString::size(&raw const data.visited),
                    vector::<string, allocator<string>>::size(&raw const (*tc).expected_values),
                    c"data.visited.size() == tc.expected_values.size()"
                );
                for i in 0..vector::<string, allocator<string>>::size(&raw const (*tc).expected_values) {
                    check_eq_2!(
                        (*VectorU32PairString::index_mut(&raw mut data.visited, i)).first,
                        i as u32,
                        c"data.visited[i].first == static_cast<uint32_t>(i)"
                    );
                    let _cmp = crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2(
                        &raw const (*VectorU32PairString::index_mut(&raw mut data.visited, i)).second,
                        vector::<string, allocator<string>>::index(&raw const (*tc).expected_values, i),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"IterateWithGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                248,
            ))
            .0,
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                248,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".as_ptr(),
                248,
            ),
            UniquePtrArrayTestIterateWithGCTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ArrayTestIterateWithGCTest>,
                    UniquePtrArrayTestIterateWithGCTest,
                >(
                    TestFactoryImpl::<ArrayTestIterateWithGCTest>::new_array_test_iterate_with_gc_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestCase {
    pub js_source: *const i8,
    pub expected_kind: ElementsKind,
    pub expected_values: vector<string, allocator<string>>,
}

impl ArrayTestCase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).expected_values);
    }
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
    pub visited: VectorU32PairString,
}

impl IterationData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorU32PairString::destroy_2(&raw mut (*this).visited); }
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
        rt::scoped!(string, val_str = string::new());
        if Value::is_undefined(Local::<Value>::arrow(&raw const element)) {
            string::assign_str_2(&raw mut val_str, c"undefined".as_ptr());
        } else if Value::is_number(Local::<Value>::arrow(&raw const element)) {
            let val = Number::value(Local::<Number>::arrow(&element.as_number()));
            if val == rt::f64_to_isize(val) as f64 {
                {
                    rt::temp!(t, string);
                    to_string_isize(t.p(), rt::f64_to_isize(val));
                    string::assign_move(&raw mut val_str, t.live());
                }
            } else {
                {
                    rt::temp!(t, string);
                    to_string_f64(t.p(), val);
                    string::assign_move(&raw mut val_str, t.live());
                }
                // Strip trailing zeroes for clean comparison with "1.5", "2.5", "3.5"
                string::erase_usize(
                    &raw mut val_str,
                    string::find_last_not_of(&raw const val_str, b'0' as i8, usize::MAX).wrapping_add(1),
                    usize::MAX,
                );
                if *string::back_mut(&raw mut val_str) as u8 == b'.' {
                    string::pop_back(&raw mut val_str);
                }
            }
        } else if Value::is_string(Local::<Value>::arrow(&raw const element)) {
            rt::object!(utf8 = Utf8Value::construct((*d).isolate, Local::<Value>::from_local(element.as_string())));
            string::assign_str_2(&raw mut val_str, Utf8Value::deref_mut(utf8));
        } else {
            string::assign_str_2(&raw mut val_str, c"unknown".as_ptr());
        }
        VectorU32PairString::emplace_back_8::<u32, *mut string, *mut u32, *mut string>(
            &raw mut (*d).visited,
            &raw mut index,
            &raw mut val_str,
        );
        CallbackResult::Continue
    }
}

impl ArrayTestIterateWithGCTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(ARRAY_TEST_ITERATE_WITH_GC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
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
