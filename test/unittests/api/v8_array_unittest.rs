// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-array-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_container::{Array, CallbackResult};
use crate::include::v8_context::Context;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_isolate::{GarbageCollectionType, Isolate};
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{NONE, READ_ONLY, SideEffectType};
use crate::include::v8_primitive::{Name, NewStringType, Number, String, Utf8Value};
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
use crate::src::base::logging::{check, check_eq, check_eq_3, check_eq_4, unreachable, v8_fatal};
use crate::src::execution::isolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::objects::elements_kind::ElementsKind;
use crate::test_::shared::copies::src::base::logging;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::interpreter::interpreter_tester::compile_run;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::{to_string_f64, to_string_isize};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateEmptyTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayTestIterateEmptyTest, base: TestWithContext);

impl ArrayTestIterateEmptyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let array = Array::make(TestWithIsolate::isolate(self), 0);
        let unreachable_callback = ArrayTestIterateEmptyTestTestBodyClosure { _empty: 0 }.to_fn();
        check!(
            array.iterate(self.context(), unreachable_callback, Ptr::null()).is_just(),
            c"array->Iterate(context(), unreachable_callback, nullptr).IsJust()"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ArrayTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IterateEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-array-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    23,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".p(),
                23,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".p(),
                23,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrArrayTestIterateEmptyTest>(
                    TestFactoryImpl::<ArrayTestIterateEmptyTest>::new_array_test_iterate_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        unreachable!()
    }
}

impl ArrayTestIterateEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_TEST_ITERATE_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ArrayTestIterateEmptyTestVtable {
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
pub struct ArrayTestIterateOneElementTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayTestIterateOneElementTest, base: TestWithContext);

impl ArrayTestIterateOneElementTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let smi_array = Array::make(TestWithIsolate::isolate(self), 0);
        let double_array = Array::make(TestWithIsolate::isolate(self), 0);
        let object_array = Array::make(TestWithIsolate::isolate(self), 0);
        let dictionary_array = Array::make(TestWithIsolate::isolate(self), 0);
        let mut data = ArrayTestIterateOneElementTestTestBodyData {
            sentinel: 42,
            context: self.context(),
            isolate: TestWithIsolate::isolate(self),
            invocation_count: 0,
        };
        let smi = Local::<Value>::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 333));
        let index: u32 = 3;
        check!(
            Ptr::to(&mut smi_array.set_u32(self.context(), index, smi)).from_just_move(),
            c"smi_array->Set(context(), kIndex, kSmi).FromJust()"
        );
        let smi_callback = ArrayTestIterateOneElementTestTestBodyClosure { _empty: 0 }.to_fn();
        check!(
            smi_array.iterate(self.context(), smi_callback, data.p().cast()).is_just(),
            c"smi_array->Iterate(context(), smi_callback, &data).IsJust()"
        );
        check_eq_3!(index + 1, data.invocation_count, c"kIndex + 1 == data.invocation_count");
        let double = Local::<Value>::from_local_number(Number::make_f64(TestWithIsolate::isolate(self), 1.5));
        check!(
            Ptr::to(&mut double_array.set_u32(self.context(), index, double)).from_just_move(),
            c"double_array->Set(context(), kIndex, kDouble).FromJust()"
        );
        let double_callback = ArrayTestIterateOneElementTestTestBodyClosure_2 { _empty: 0 }.to_fn();
        check!(
            double_array.iterate(self.context(), double_callback, data.p().cast()).is_just(),
            c"double_array->Iterate(context(), double_callback, &data).IsJust()"
        );
        // An "object" in the ElementsKind sense.
        let object = Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<4, 4>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"foo\0")),
            NewStringType::Normal,
        ));
        check!(
            Ptr::to(&mut object_array.set_u32(self.context(), index, object)).from_just_move(),
            c"object_array->Set(context(), kIndex, kObject).FromJust()"
        );
        let object_callback = ArrayTestIterateOneElementTestTestBodyClosure_3 { _empty: 0 }.to_fn();
        check!(
            object_array.iterate(self.context(), object_callback, data.p().cast()).is_just(),
            c"object_array->Iterate(context(), object_callback, &data).IsJust()"
        );
        let zero = String::new_from_utf8_literal_with_type::<2, 2>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"0\0")),
            NewStringType::Normal,
        );
        check!(
            Ptr::to(&mut dictionary_array.define_own_property(self.context(), Local::from_local(zero), smi, READ_ONLY))
                .from_just_move(),
            c"dictionary_array->DefineOwnProperty(context(), zero, kSmi, v8::ReadOnly) .FromJust()"
        );
        let dictionary_callback = ArrayTestIterateOneElementTestTestBodyClosure_4 { _empty: 0 }.to_fn();
        check!(
            dictionary_array.iterate(self.context(), dictionary_callback, data.p().cast()).is_just(),
            c"dictionary_array->Iterate(context(), dictionary_callback, &data) .IsJust()"
        );
    }
}

pub static ARRAY_TEST_ITERATE_ONE_ELEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_one_element_test_test_info() {
    *ARRAY_TEST_ITERATE_ONE_ELEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ArrayTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IterateOneElement".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-array-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    33,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".p(),
                33,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".p(),
                33,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrArrayTestIterateOneElementTest>(
                    TestFactoryImpl::<ArrayTestIterateOneElementTest>::new_array_test_iterate_one_element_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateOneElementTestTestBodyData {
    pub sentinel: i32,
    pub context: Local<Context>,
    pub isolate: Ptr<Isolate>,
    pub invocation_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateOneElementTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateOneElementTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        let d = data.cast::<ArrayTestIterateOneElementTestTestBodyData>();
        check_eq!(42, d.sentinel, c"42 == d->sentinel");
        d.m().invocation_count = d.invocation_count.wrapping_add(1);
        if index != 3 {
            check!(element.is_undefined(), c"element->IsUndefined()");
            return CallbackResult::Continue;
        }
        let _cmp = 333.0 == Ptr::to(&mut element.number_value(d.context)).from_just_move();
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
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        let d = data.cast::<ArrayTestIterateOneElementTestTestBodyData>();
        check_eq!(42, d.sentinel, c"42 == d->sentinel");
        if index != 3 {
            check!(element.is_undefined(), c"element->IsUndefined()");
            return CallbackResult::Continue;
        }
        check_eq!(
            1.5,
            Ptr::to(&mut element.number_value(d.context)).from_just_move(),
            c"1.5 == element->NumberValue(d->context).FromJust()"
        );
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
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        let d = data.cast::<ArrayTestIterateOneElementTestTestBodyData>();
        check_eq!(42, d.sentinel, c"42 == d->sentinel");
        if index != 3 {
            check!(element.is_undefined(), c"element->IsUndefined()");
            return CallbackResult::Continue;
        }
        let _cmp = 3 == index;
        rt::check!(_cmp, v8_fatal, c"kIndex == index");
        let str_ = Ptr::to(&mut element.to_string(d.context)).to_local_checked();
        let _cmp: bool = {
            rt::temp!(t, Utf8Value);
            t.p().construct(d.isolate, Local::from_local(str_));
            0 == strcmp(c"foo".as_ptr(), (*t.live()).deref_mut().raw())
        };
        rt::check!(_cmp, v8_fatal, c"0 == strcmp(\"foo\", *String::Utf8Value(d->isolate, str))");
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
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        let d = data.cast::<ArrayTestIterateOneElementTestTestBodyData>();
        check_eq!(42, d.sentinel, c"42 == d->sentinel");
        check_eq_4!(0, index, c"0 == index");
        let _cmp = 333.0 == Ptr::to(&mut element.number_value(d.context)).from_just_move();
        rt::check!(_cmp, v8_fatal, c"333 == element->NumberValue(d->context).FromJust()");
        CallbackResult::Continue
    }
}

impl ArrayTestIterateOneElementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_TEST_ITERATE_ONE_ELEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ArrayTestIterateOneElementTestVtable {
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

pub unsafe fn get_element(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
    check!(validate_callback_info_value_property_callback_info(info), c"i::ValidateCallbackInfo(info)");
    let isolate = info.get_isolate();
    let zero_str =
        String::new_from_utf8_literal_with_type::<2, 2>(isolate, Ptr::new(rt::literal(b"0\0")), NewStringType::Normal);
    let zero_num = Local::<Value>::from_local_number(Number::make_i32(isolate, 123));
    check!(
        Ptr::to(&mut name.equals(isolate.get_current_context(), Local::from_local(zero_str))).from_just_move(),
        c"name->Equals(isolate->GetCurrentContext(), zero_str).FromJust()"
    );
    Ptr::to(&mut info.get_return_value()).set_local(zero_num);
}

pub unsafe fn get_element_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    get_element(rt::same_bytes(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateAccessorElementsTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayTestIterateAccessorElementsTest, base: TestWithContext);

impl ArrayTestIterateAccessorElementsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // {set_accessor} doesn't automatically set the length.
        let array = Array::make(TestWithIsolate::isolate(self), 1);
        let mut data = ArrayTestIterateAccessorElementsTestTestBodyData {
            sentinel: 42,
            context: self.context(),
            isolate: TestWithIsolate::isolate(self),
        };
        let zero = String::new_from_utf8_literal_with_type::<2, 2>(
            TestWithIsolate::isolate(self),
            Ptr::new(rt::literal(b"0\0")),
            NewStringType::Normal,
        );
        check!(
            Ptr::to(&mut array.set_native_data_property(
                self.context(),
                Local::from_local(zero),
                Some(get_element_plain),
                None,
                Local::new(),
                NONE,
                SideEffectType::HasSideEffect,
                SideEffectType::HasSideEffect
            ))
            .from_just_move(),
            c"array->SetNativeDataProperty(context(), zero, GetElement).FromJust()"
        );
        let callback = ArrayTestIterateAccessorElementsTestTestBodyClosure { _empty: 0 }.to_fn();
        check!(
            array.iterate(self.context(), callback, data.p().cast()).is_just(),
            c"array->Iterate(context(), callback, &data).IsJust()"
        );
        // Callback has been called at least once.
        let _cmp = 234 == data.sentinel;
        rt::check!(_cmp, v8_fatal, c"234 == data.sentinel");
    }
}

pub static ARRAY_TEST_ITERATE_ACCESSOR_ELEMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_accessor_elements_test_test_info() {
    *ARRAY_TEST_ITERATE_ACCESSOR_ELEMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"IterateAccessorElements".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".p(), 123), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayTestIterateAccessorElementsTest>(TestFactoryImpl::<ArrayTestIterateAccessorElementsTest>::new_array_test_iterate_accessor_elements_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateAccessorElementsTestTestBodyData {
    pub sentinel: i32,
    pub context: Local<Context>,
    pub isolate: Ptr<Isolate>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateAccessorElementsTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateAccessorElementsTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        let d = data.cast::<ArrayTestIterateAccessorElementsTestTestBodyData>();
        check_eq_4!(0, index, c"0 == index");
        let _cmp = 123.0 == Ptr::to(&mut element.number_value(d.context)).from_just_move();
        rt::check!(_cmp, v8_fatal, c"123 == element->NumberValue(d->context).FromJust()");
        d.m().sentinel = 234;
        CallbackResult::Continue
    }
}

impl ArrayTestIterateAccessorElementsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_TEST_ITERATE_ACCESSOR_ELEMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ArrayTestIterateAccessorElementsTestVtable {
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
pub struct ArrayTestIterateEarlyTerminationTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayTestIterateEarlyTerminationTest, base: TestWithContext);

impl ArrayTestIterateEarlyTerminationTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let array = Array::make(TestWithIsolate::isolate(self), 0);
        let value = Local::<Value>::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 333));
        check!(
            Ptr::to(&mut array.set_u32(self.context(), 0, value)).from_just_move(),
            c"array->Set(context(), 0, kValue).FromJust()"
        );
        check!(
            Ptr::to(&mut array.set_u32(self.context(), 1, value)).from_just_move(),
            c"array->Set(context(), 1, kValue).FromJust()"
        );
        check!(
            Ptr::to(&mut array.set_u32(self.context(), 2, value)).from_just_move(),
            c"array->Set(context(), 2, kValue).FromJust()"
        );
        let exception_callback = ArrayTestIterateEarlyTerminationTestTestBodyClosure { _empty: 0 }.to_fn();
        check!(
            array.iterate(self.context(), exception_callback, Ptr::null()).is_nothing(),
            c"array->Iterate(context(), exception_callback, nullptr).IsNothing()"
        );
        let break_callback = ArrayTestIterateEarlyTerminationTestTestBodyClosure_2 { _empty: 0 }.to_fn();
        check!(
            array.iterate(self.context(), break_callback, Ptr::null()).is_just(),
            c"array->Iterate(context(), break_callback, nullptr).IsJust()"
        );
    }
}

pub static ARRAY_TEST_ITERATE_EARLY_TERMINATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_early_termination_test_test_info() {
    *ARRAY_TEST_ITERATE_EARLY_TERMINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"IterateEarlyTermination".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".p(), 147), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayTestIterateEarlyTerminationTest>(TestFactoryImpl::<ArrayTestIterateEarlyTerminationTest>::new_array_test_iterate_early_termination_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateEarlyTerminationTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateEarlyTerminationTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        check_eq_4!(0, index, c"0 == index");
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
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        check_eq_4!(0, index, c"0 == index");
        CallbackResult::Break
    }
}

impl ArrayTestIterateEarlyTerminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_TEST_ITERATE_EARLY_TERMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ArrayTestIterateEarlyTerminationTestVtable {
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
pub struct ArrayTestIterateWithUndefinedTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayTestIterateWithUndefinedTest, base: TestWithContext);

impl ArrayTestIterateWithUndefinedTest {
    pub unsafe fn test_body(&self) {
        let array = compile_run(c"(function() { return [0.2,undefined,8.1]; })()".p()).as_array_();
        check!(array.is_array(), c"array->IsArray()");
        let mut data = ArrayTestIterateWithUndefinedTestTestBodyData { context: self.context() };
        let callback = ArrayTestIterateWithUndefinedTestTestBodyClosure { _empty: 0 }.to_fn();
        check!(
            array.iterate(self.context(), callback, data.p().cast()).is_just(),
            c"array->Iterate(context(), callback, &data).IsJust()"
        );
    }
}

pub static ARRAY_TEST_ITERATE_WITH_UNDEFINED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_with_undefined_test_test_info() {
    *ARRAY_TEST_ITERATE_WITH_UNDEFINED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ArrayTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IterateWithUndefined".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-array-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    170,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".p(),
                170,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".p(),
                170,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrArrayTestIterateWithUndefinedTest>(
                    TestFactoryImpl::<ArrayTestIterateWithUndefinedTest>::new_array_test_iterate_with_undefined_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, index: u32, element: Local<Value>, data: Ptr<rt::c_void>) -> CallbackResult {
        let d = data.cast::<ArrayTestIterateWithUndefinedTestTestBodyData>();
        match index {
            0 => {
                check_eq!(
                    Ptr::to(&mut element.number_value(d.context)).from_just_move(),
                    0.2,
                    c"element->NumberValue(d->context).FromJust() == 0.2"
                );
            }
            1 => {
                check!(element.is_undefined(), c"element->IsUndefined()");
            }
            2 => {
                check_eq!(
                    Ptr::to(&mut element.number_value(d.context)).from_just_move(),
                    8.1,
                    c"element->NumberValue(d->context).FromJust() == 8.1"
                );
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
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_TEST_ITERATE_WITH_UNDEFINED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ArrayTestIterateWithUndefinedTestVtable {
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
pub struct ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest, base: TestWithContext);

impl ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let result = compile_run(TEST_BODY_SOURCE.p().cast());
        check!(
            result.is_boolean() && !result.as_boolean().value(),
            c"result->IsBoolean() && !result.As<Boolean>()->Value()"
        );
        check!(
            Protectors::is_array_iterator_lookup_chain_intact(isolate::Isolate::Current()),
            c"internal::Protectors::IsArrayIteratorLookupChainIntact( internal::Isolate::Current())"
        );
    }
}

pub static ARRAY_TEST_ITERATOR_ATTRIBUTE_CHANGE_SHOULD_NOT_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterator_attribute_change_should_not_invalidate_array_iterator_protect_cell_test_test_info()
 {
    *ARRAY_TEST_ITERATOR_ATTRIBUTE_CHANGE_SHOULD_NOT_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 202)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".p(), 202), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".p(), 202), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest>(TestFactoryImpl::<ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest>::new_array_test_iterator_attribute_change_should_not_invalidate_array_iterator_protect_cell_test())).0).release().cast())
    };
}

pub static TEST_BODY_SOURCE: rt::Const<[i8; 284]> = rt::Const::new(rt::chars(b"\n    (\"use strict\");\n    let threw = false;\n    try {\n      Object.defineProperty(Array.prototype, Symbol.iterator, {\n        writable: false,\n        configurable: false,\n        enumerable: true,\n      });\n    } catch (e) {\n      threw = e instanceof TypeError;\n    }\n    threw;\n  "));

impl ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ARRAY_TEST_ITERATOR_ATTRIBUTE_CHANGE_SHOULD_NOT_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ArrayTestIteratorAttributeChangeShouldNotInvalidateArrayIteratorProtectCellTestVtable {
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
pub struct ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest, base: TestWithContext);

impl ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let result = compile_run(
            ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_BODY_SOURCE
                .p()
                .cast(),
        );
        check!(
            result.is_boolean() && !result.as_boolean().value(),
            c"result->IsBoolean() && !result.As<Boolean>()->Value()"
        );
        check!(
            !Protectors::is_array_iterator_lookup_chain_intact(isolate::Isolate::Current()),
            c"!internal::Protectors::IsArrayIteratorLookupChainIntact( internal::Isolate::Current())"
        );
    }
}

pub static ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterator_value_change_should_invalidate_array_iterator_protect_cell_test_test_info() {
    *ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratorValueChangeShouldInvalidateArrayIteratorProtectCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 226)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".p(), 226), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-array-unittest.cc".p(), 226), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest>(TestFactoryImpl::<ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest>::new_array_test_iterator_value_change_should_invalidate_array_iterator_protect_cell_test())).0).release().cast())
    };
}

pub static ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_TEST_BODY_SOURCE: rt::Const<[i8; 223]> = rt::Const::new(rt::chars(b"\n    (\"use strict\");\n    let threw = false;\n    try {\n      Object.defineProperty(Array.prototype, Symbol.iterator, {\n        value: 42,\n      });\n    } catch (e) {\n      threw = e instanceof TypeError;\n    }\n    threw;\n  "));

impl ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            ARRAY_TEST_ITERATOR_VALUE_CHANGE_SHOULD_INVALIDATE_ARRAY_ITERATOR_PROTECT_CELL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
    type_info: ptr::null(),
    slots: ArrayTestIteratorValueChangeShouldInvalidateArrayIteratorProtectCellTestVtable {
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
pub struct ArrayTestIterateWithGCTest {
    pub base: TestWithContext,
}

rt::derives!(ArrayTestIterateWithGCTest, base: TestWithContext);

impl ArrayTestIterateWithGCTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.expose_gc.set(true);
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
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
            rt::scoped!(
                [string; 3],
                t = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"20".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().m() = ArrayTestCase {
                js_source: c"[10, 20, 30]".p(),
                expected_kind: ElementsKind::PACKED_SMI_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_2 = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(1).m() = ArrayTestCase {
                js_source: c"(() => { const a = [10, 20, 30]; delete a[1]; return a; })()".p(),
                expected_kind: ElementsKind::HOLEY_SMI_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_2.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_3 = [
                    string::with_value(c"foo".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"bar".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"baz".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(2).m() = ArrayTestCase {
                js_source: c"['foo', 'bar', 'baz']".p(),
                expected_kind: ElementsKind::PACKED_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_3.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_4 = [
                    string::with_value(c"foo".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"baz".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(3).m() = ArrayTestCase {
                js_source: c"(() => { const a = ['foo', 'bar', 'baz']; delete a[1]; return a; })()".p(),
                expected_kind: ElementsKind::HOLEY_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_4.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_5 = [
                    string::with_value(c"1.5".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"2.5".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"3.5".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(4).m() = ArrayTestCase {
                js_source: c"[1.5, 2.5, 3.5]".p(),
                expected_kind: ElementsKind::PACKED_DOUBLE_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_5.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_6 = [
                    string::with_value(c"1.5".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"3.5".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(5).m() = ArrayTestCase {
                js_source: c"(() => { const a = [1.5, 2.5, 3.5]; delete a[1]; return a; })()".p(),
                expected_kind: ElementsKind::HOLEY_DOUBLE_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_6.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_7 = [
                    string::with_value(c"a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"b".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(6).m() = ArrayTestCase {
                js_source: c"Object.preventExtensions(['a', 'b', 'c'])".p(),
                expected_kind: ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_7.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_8 = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"20".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(7).m() = ArrayTestCase {
                js_source: c"Object.preventExtensions([10, 20, 30])".p(),
                expected_kind: ElementsKind::PACKED_NONEXTENSIBLE_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_8.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_9 = [
                    string::with_value(c"a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(8).m() = ArrayTestCase {
                js_source: c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.preventExtensions(a); })()"
                    .p(),
                expected_kind: ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_9.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_10 = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(9).m() = ArrayTestCase {
                js_source: c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.preventExtensions(a); })()"
                    .p(),
                expected_kind: ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_10.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_11 = [
                    string::with_value(c"a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"b".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(10).m() = ArrayTestCase {
                js_source: c"Object.seal(['a', 'b', 'c'])".p(),
                expected_kind: ElementsKind::PACKED_SEALED_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_11.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_12 = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"20".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(11).m() = ArrayTestCase {
                js_source: c"Object.seal([10, 20, 30])".p(),
                expected_kind: ElementsKind::PACKED_SEALED_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_12.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_13 = [
                    string::with_value(c"a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(12).m() = ArrayTestCase {
                js_source: c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.seal(a); })()".p(),
                expected_kind: ElementsKind::HOLEY_SEALED_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_13.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_14 = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(13).m() = ArrayTestCase {
                js_source: c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.seal(a); })()".p(),
                expected_kind: ElementsKind::HOLEY_SEALED_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_14.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_15 = [
                    string::with_value(c"a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"b".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(14).m() = ArrayTestCase {
                js_source: c"Object.freeze(['a', 'b', 'c'])".p(),
                expected_kind: ElementsKind::PACKED_FROZEN_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_15.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_16 = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"20".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(15).m() = ArrayTestCase {
                js_source: c"Object.freeze([10, 20, 30])".p(),
                expected_kind: ElementsKind::PACKED_FROZEN_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_16.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_17 = [
                    string::with_value(c"a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(16).m() = ArrayTestCase {
                js_source: c"(() => { const a = ['a', 'b', 'c']; delete a[1]; return Object.freeze(a); })()".p(),
                expected_kind: ElementsKind::HOLEY_FROZEN_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_17.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_18 = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"undefined".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(17).m() = ArrayTestCase {
                js_source: c"(() => { const a = [10, 20, 30]; delete a[1]; return Object.freeze(a); })()".p(),
                expected_kind: ElementsKind::HOLEY_FROZEN_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_18.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 2],
                t_19 = [
                    string::with_value(c"a".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"b".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(18).m() = ArrayTestCase {
                js_source: c"(() => { const a = []; a[0] = 'a'; a[10000] = 'b'; return a; })()".p(),
                expected_kind: ElementsKind::DICTIONARY_ELEMENTS,
                expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    t_19.p().raw(),
                )),
            };
            rt::scoped!(
                [string; 3],
                t_20 = [
                    string::with_value(c"10".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"20".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"30".p(), rt::zeroed!(allocator<i8>))
                ]
            );
            *test_cases.cast::<ArrayTestCase>().add(19).m() = ArrayTestCase { js_source: c"(() => { const a = [10, 20, 30]; Object.defineProperty(a, '0', {value: 10, configurable: false, writable: false}); return a; })()".p(), expected_kind: ElementsKind::DICTIONARY_ELEMENTS, expected_values: vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_20.p().raw())) };
            *test_cases.cast::<ArrayTestCase>().add(20).m() = ArrayTestCase {
                js_source: c"[]".p(),
                expected_kind: ElementsKind::PACKED_SMI_ELEMENTS,
                expected_values: vector::new(),
            };
        }
        let _test_cases = rt::guard(test_cases);
        for tc in rt::each_in(test_cases) {
            let array = TestWithIsolate::run_js(self, tc.js_source).as_array_();
            check!(array.is_array(), c"array->IsArray()");
            let i_array = Utils::open_direct_handle_array(array.deref());
            check_eq!(i_array.get_elements_kind(), tc.expected_kind, c"i_array->GetElementsKind() == tc.expected_kind");
            rt::scoped!(
                IterationData,
                data = IterationData {
                    isolate: TestWithIsolate::isolate(self),
                    context: self.context(),
                    visited: VectorU32PairString::new()
                }
            );
            let callback = ArrayTestIterateWithGCTestTestBodyClosure { _empty: 0 }.to_fn();
            check!(
                array.iterate(self.context(), callback, data.p().cast()).is_just(),
                c"array->Iterate(context(), callback, &data).IsJust()"
            );
            if matches!(tc.expected_kind, ElementsKind::DICTIONARY_ELEMENTS)
                && tc.expected_values.size() == 2
                && eq_str(tc.expected_values.index(0), c"a".p())
                && eq_str(tc.expected_values.index(1), c"b".p())
            {
                check_eq_3!(data.visited.size(), 2, c"data.visited.size() == 2");
                check_eq_3!(data.visited.index_mut(0).first, 0, c"data.visited[0].first == 0");
                let _cmp = cmp_eq_impl_string_2(data.visited.index_mut(0).second.p(), c"a".p());
                rt::check!(_cmp, v8_fatal, c"data.visited[0].second == \"a\"");
                check_eq_3!(data.visited.index_mut(1).first, 10000, c"data.visited[1].first == 10000");
                let _cmp = cmp_eq_impl_string_2(data.visited.index_mut(1).second.p(), c"b".p());
                rt::check!(_cmp, v8_fatal, c"data.visited[1].second == \"b\"");
            } else {
                check_eq!(
                    data.visited.size(),
                    tc.expected_values.size(),
                    c"data.visited.size() == tc.expected_values.size()"
                );
                for i in 0..tc.expected_values.size() {
                    check_eq!(
                        data.visited.index_mut(i).first,
                        i as u32,
                        c"data.visited[i].first == static_cast<uint32_t>(i)"
                    );
                    let _cmp = logging::cmp_eq_impl_string_2(
                        data.visited.index_mut(i).second.p(),
                        tc.expected_values.index(i),
                    );
                    rt::check!(_cmp, v8_fatal, c"data.visited[i].second == tc.expected_values[i]");
                }
            }
        }
    }
}

pub static ARRAY_TEST_ITERATE_WITH_GC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_array_test_iterate_with_gc_test_test_info() {
    *ARRAY_TEST_ITERATE_WITH_GC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ArrayTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IterateWithGC".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-array-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    248,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".p(),
                248,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-array-unittest.cc".p(),
                248,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrArrayTestIterateWithGCTest>(
                    TestFactoryImpl::<ArrayTestIterateWithGCTest>::new_array_test_iterate_with_gc_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestCase {
    pub js_source: Ptr<i8>,
    pub expected_kind: ElementsKind,
    pub expected_values: vector<string, allocator<string>>,
}

impl ArrayTestCase {
    #[inline]
    pub unsafe fn destroy(&self) { self.expected_values.destroy_2(); }
}

impl rt::Destroy for ArrayTestCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayTestCase) { ArrayTestCase::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IterationData {
    pub isolate: Ptr<Isolate>,
    pub context: Local<Context>,
    pub visited: VectorU32PairString,
}

impl IterationData {
    #[inline]
    pub unsafe fn destroy(&self) { self.visited.destroy_2(); }
}

impl rt::Destroy for IterationData {
    #[inline(always)]
    unsafe fn destroy(this: *mut IterationData) { IterationData::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayTestIterateWithGCTestTestBodyClosure {
    pub _empty: u8,
}

impl ArrayTestIterateWithGCTestTestBodyClosure {
    #[inline]
    pub unsafe fn __invoke(index: u32, element: Local<Value>, data_ptr: Ptr<rt::c_void>) -> CallbackResult {
        rt::zeroed!(Self).call(index, element, data_ptr)
    }

    pub unsafe fn __invoke_plain(p0: u32, p1: usize, p2: *mut rt::c_void) -> i32 {
        Self::__invoke(p0, rt::same_bytes(p1), Ptr::new(p2)) as i32
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(u32, usize, *mut rt::c_void) -> i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, mut index: u32, element: Local<Value>, data_ptr: Ptr<rt::c_void>) -> CallbackResult {
        let d = data_ptr.cast::<IterationData>();
        // Perform GC within the iteration callback.
        d.isolate.request_garbage_collection_for_testing(GarbageCollectionType::FullGarbageCollection);
        // Also allocate some new objects in the heap.
        let allocated_str = String::new_from_utf8_literal_with_type::<11, 11>(
            d.isolate,
            Ptr::new(rt::literal(b"test_alloc\0")),
            NewStringType::Normal,
        );
        check!(!allocated_str.base.is_empty(), c"!allocated_str.IsEmpty()");
        rt::scoped!(string, val_str = string::new());
        if element.is_undefined() {
            val_str.assign_str_2(c"undefined".p());
        } else if element.is_number() {
            let val = element.as_number().value();
            if val == rt::f64_to_isize(val) as f64 {
                rt::temp!(t, string);
                val_str.assign_move({
                    to_string_isize(t.p().raw(), rt::f64_to_isize(val));
                    t.live()
                });
            } else {
                {
                    rt::temp!(t, string);
                    val_str.assign_move({
                        to_string_f64(t.p().raw(), val);
                        t.live()
                    });
                }
                // Strip trailing zeroes for clean comparison with "1.5", "2.5", "3.5"
                val_str.erase_usize(val_str.find_last_not_of(b'0' as i8, usize::MAX).wrapping_add(1), usize::MAX);
                if *val_str.back_mut() as u8 == b'.' {
                    val_str.pop_back();
                }
            }
        } else if element.is_string() {
            rt::object!(utf8 = Utf8Value::construct(d.isolate, Local::from_local(element.as_string())));
            val_str.assign_str_2((*utf8).deref_mut());
        } else {
            val_str.assign_str_2(c"unknown".p());
        }
        d.visited.emplace_back_ref_3::<Ptr<string>, _, _>(index.p(), val_str.p());
        CallbackResult::Continue
    }
}

impl ArrayTestIterateWithGCTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ARRAY_TEST_ITERATE_WITH_GC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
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
        type_info: ptr::null(),
        slots: ArrayTestIterateWithGCTestVtable {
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
