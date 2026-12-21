// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/debug/debug-property-iterator-unittest.cc

use std::ptr;
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStoreInitializationMode};
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Name, NewStringType, Number, String, WriteFlags, null};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_typed_array::Uint8Array;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrDebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest,
    UniquePtrDebugPropertyIteratorTestSkipsIndicesOnArraysTest,
    UniquePtrDebugPropertyIteratorTestSkipsIndicesOnObjectsTest,
    UniquePtrDebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest,
    UniquePtrDebugPropertyIteratorTestWalksPrototypeChainTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::macros::arraysize;
use crate::src::debug::debug_interface::PropertyIterator;
use crate::src::debug::debug_property_iterator::DebugPropertyIterator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_ptrrtcvoid;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_false_2, assert_true,
    assert_true_2, expect_false, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestWalksPrototypeChainTest {
    pub base: TestWithContext,
}

rt::derives!(DebugPropertyIteratorTestWalksPrototypeChainTest, base: TestWithContext);

impl DebugPropertyIteratorTestWalksPrototypeChainTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let object = Object::make(TestWithIsolate::isolate(self));
        assert_true!(object.create_data_property(self.context(), Local::from_local(String::new_from_utf8_literal_with_type::<13, 13>(TestWithIsolate::isolate(self), Ptr::new(rt::literal(b"own_property\0")), NewStringType::Normal)), Local::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 42))).from_maybe(Ptr::to(&mut false)), c"../../test/unittests/debug/debug-property-iterator-unittest.cc", c"object ->CreateDataProperty( context(), String::NewFromUtf8Literal(isolate(), \"own_property\"), Number::New(isolate(), 42)) .FromMaybe(false)", 32);
        let prototype = Object::make(TestWithIsolate::isolate(self));
        assert_true!(
            object.set_prototype(self.context(), Local::from_local_object(prototype)).from_maybe(Ptr::to(&mut false)),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"object->SetPrototype(context(), prototype).FromMaybe(false)",
            35
        );
        assert_true!(prototype.create_data_property(self.context(), Local::from_local(String::new_from_utf8_literal_with_type::<19, 19>(TestWithIsolate::isolate(self), Ptr::new(rt::literal(b"prototype_property\0")), NewStringType::Normal)), Local::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 21))).from_maybe(Ptr::to(&mut false)), c"../../test/unittests/debug/debug-property-iterator-unittest.cc", c"prototype ->CreateDataProperty(context(), String::NewFromUtf8Literal( isolate(), \"prototype_property\"), Number::New(isolate(), 21)) .FromMaybe(false)", 41);
        rt::scoped!(unique_ptr<PropertyIterator, default_delete<PropertyIterator>>, iterator = PropertyIterator::create(self.context(), object, false));
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptrrtcvoid(c"iterator".p(), c"nullptr".p(), iterator.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(),
                            44,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        assert_false!(
            iterator.arrow().cast::<DebugPropertyIterator>().done(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Done()",
            45
        );
        expect_true!(
            iterator.arrow().cast::<DebugPropertyIterator>().is_own(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->is_own()",
            46
        );
        rt::local!(name_buffer, [i8; 100]);
        iterator.arrow().cast::<DebugPropertyIterator>().name().as_string().write_utf8(
            TestWithIsolate::isolate(self),
            name_buffer.cast(),
            rt::len(name_buffer),
            WriteFlags::NULL_TERMINATE as i32,
            Ptr::null(),
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"own_property\"".p(), c"std::string(name_buffer)".p(), Ptr::new(rt::literal(b"own_property\0")), Ptr::to(&mut rt::scoped(string::with_value(name_buffer.cast(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(),
                        51,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_true!(
            iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Advance().FromMaybe(false)",
            52
        );
        assert_false!(
            iterator.arrow().cast::<DebugPropertyIterator>().done(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Done()",
            54
        );
        expect_true!(
            iterator.arrow().cast::<DebugPropertyIterator>().is_own(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->is_own()",
            55
        );
        iterator.arrow().cast::<DebugPropertyIterator>().name().as_string().write_utf8(
            TestWithIsolate::isolate(self),
            name_buffer.cast(),
            rt::len(name_buffer),
            WriteFlags::NULL_TERMINATE as i32,
            Ptr::null(),
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"own_property\"".p(), c"std::string(name_buffer)".p(), Ptr::new(rt::literal(b"own_property\0")), Ptr::to(&mut rt::scoped(string::with_value(name_buffer.cast(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(),
                        59,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_true!(
            iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Advance().FromMaybe(false)",
            60
        );
        assert_false!(
            iterator.arrow().cast::<DebugPropertyIterator>().done(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Done()",
            62
        );
        expect_false!(
            iterator.arrow().cast::<DebugPropertyIterator>().is_own(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->is_own()",
            63
        );
        iterator.arrow().cast::<DebugPropertyIterator>().name().as_string().write_utf8(
            TestWithIsolate::isolate(self),
            name_buffer.cast(),
            rt::len(name_buffer),
            WriteFlags::NULL_TERMINATE as i32,
            Ptr::null(),
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 19], string, ()>(c"\"prototype_property\"".p(), c"std::string(name_buffer)".p(), Ptr::new(rt::literal(b"prototype_property\0")), Ptr::to(&mut rt::scoped(string::with_value(name_buffer.cast(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(),
                        67,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_true!(
            iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Advance().FromMaybe(false)",
            68
        );
        assert_false_2!(
            iterator.arrow().cast::<DebugPropertyIterator>().done(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Done()",
            70
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugPropertyIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"WalksPrototypeChain".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 22)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 22), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 22), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugPropertyIteratorTestWalksPrototypeChainTest>(TestFactoryImpl::<DebugPropertyIteratorTestWalksPrototypeChainTest>::new_debug_property_iterator_test_walks_prototype_chain_test())).0).release().cast())
    };
}

impl DebugPropertyIteratorTestWalksPrototypeChainTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_PROPERTY_ITERATOR_TEST_WALKS_PROTOTYPE_CHAIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestWalksPrototypeChainTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest),
    pub setup: unsafe fn(*mut DebugPropertyIteratorTestWalksPrototypeChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_WALKS_PROTOTYPE_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestWalksPrototypeChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugPropertyIteratorTestWalksPrototypeChainTestVtable {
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

pub static MAY_ACCESS: rt::Global<bool> = rt::Global::new(true);

pub unsafe fn access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    *MAY_ACCESS.p()
}

pub unsafe fn access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest {
    pub base: TestWithContext,
}

rt::derives!(DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest, base: TestWithContext);

impl DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let object_template = ObjectTemplate::make(TestWithIsolate::isolate(self), Local::new());
        object_template.set_access_check_callback(Some(access_check_plain), Local::new());
        let object = Ptr::to(&mut object_template.new_instance(self.context())).to_local_checked();
        assert_true!(object.create_data_property(self.context(), Local::from_local(String::new_from_utf8_literal_with_type::<13, 13>(TestWithIsolate::isolate(self), Ptr::new(rt::literal(b"own_property\0")), NewStringType::Normal)), Local::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 42))).from_maybe(Ptr::to(&mut false)), c"../../test/unittests/debug/debug-property-iterator-unittest.cc", c"object ->CreateDataProperty( context(), String::NewFromUtf8Literal(isolate(), \"own_property\"), Number::New(isolate(), 42)) .FromMaybe(false)", 93);
        rt::scoped!(unique_ptr<PropertyIterator, default_delete<PropertyIterator>>, iterator = PropertyIterator::create(self.context(), object, false));
        *MAY_ACCESS.p().m() = false;
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptrrtcvoid(c"iterator".p(), c"nullptr".p(), iterator.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(),
                            97,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        assert_false!(
            iterator.arrow().cast::<DebugPropertyIterator>().done(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Done()",
            98
        );
        expect_true!(
            iterator.arrow().cast::<DebugPropertyIterator>().is_own(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->is_own()",
            99
        );
        rt::local!(name_buffer, [i8; 100]);
        iterator.arrow().cast::<DebugPropertyIterator>().name().as_string().write_utf8(
            TestWithIsolate::isolate(self),
            name_buffer.cast(),
            rt::len(name_buffer),
            WriteFlags::NULL_TERMINATE as i32,
            Ptr::null(),
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"own_property\"".p(), c"std::string(name_buffer)".p(), Ptr::new(rt::literal(b"own_property\0")), Ptr::to(&mut rt::scoped(string::with_value(name_buffer.cast(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(),
                        104,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_true!(
            iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Advance().FromMaybe(false)",
            105
        );
        assert_true_2!(
            iterator.arrow().cast::<DebugPropertyIterator>().done(),
            c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
            c"iterator->Done()",
            107
        );
    }
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_DOEST_WALKS_PROTOTYPE_CHAIN_IF_INACCESIBLE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_debug_property_iterator_test_doest_walks_prototype_chain_if_inaccesible_test_test_info() {
    *DEBUG_PROPERTY_ITERATOR_TEST_DOEST_WALKS_PROTOTYPE_CHAIN_IF_INACCESIBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugPropertyIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoestWalksPrototypeChainIfInaccesible".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 80)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 80), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 80), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest>(TestFactoryImpl::<DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest>::new_debug_property_iterator_test_doest_walks_prototype_chain_if_inaccesible_test())).0).release().cast())
    };
}

impl DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_PROPERTY_ITERATOR_TEST_DOEST_WALKS_PROTOTYPE_CHAIN_IF_INACCESIBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest),
    pub setup: unsafe fn(
        *mut DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_DOEST_WALKS_PROTOTYPE_CHAIN_IF_INACCESIBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugPropertyIteratorTestDoestWalksPrototypeChainIfInaccesibleTestVtable {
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
pub struct DebugPropertyIteratorTestSkipsIndicesOnArraysTest {
    pub base: TestWithContext,
}

rt::derives!(DebugPropertyIteratorTestSkipsIndicesOnArraysTest, base: TestWithContext);

impl DebugPropertyIteratorTestSkipsIndicesOnArraysTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let mut elements: [Local<Value>; 2] = [
            Local::<Value>::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 21)),
            Local::<Value>::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 42)),
        ];
        let array = Array::make_value(TestWithIsolate::isolate(self), elements.p().cast(), arraysize!(elements));
        rt::scoped!(unique_ptr<PropertyIterator, default_delete<PropertyIterator>>, iterator = PropertyIterator::create(self.context(), Local::from_local_array(array), true));
        while !iterator.arrow().cast::<DebugPropertyIterator>().done() {
            assert_false!(
                iterator.arrow().cast::<DebugPropertyIterator>().is_array_index(),
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
                c"iterator->is_array_index()",
                121
            );
            assert_true_2!(
                iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)),
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
                c"iterator->Advance().FromMaybe(false)",
                122
            );
        }
    }
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_ARRAYS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_property_iterator_test_skips_indices_on_arrays_test_test_info() {
    *DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_ARRAYS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugPropertyIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SkipsIndicesOnArrays".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 110)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 110), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 110), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugPropertyIteratorTestSkipsIndicesOnArraysTest>(TestFactoryImpl::<DebugPropertyIteratorTestSkipsIndicesOnArraysTest>::new_debug_property_iterator_test_skips_indices_on_arrays_test())).0).release().cast())
    };
}

impl DebugPropertyIteratorTestSkipsIndicesOnArraysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_ARRAYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestSkipsIndicesOnArraysTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest),
    pub setup: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnArraysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_ARRAYS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestSkipsIndicesOnArraysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugPropertyIteratorTestSkipsIndicesOnArraysTestVtable {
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
pub struct DebugPropertyIteratorTestSkipsIndicesOnObjectsTest {
    pub base: TestWithContext,
}

rt::derives!(DebugPropertyIteratorTestSkipsIndicesOnObjectsTest, base: TestWithContext);

impl DebugPropertyIteratorTestSkipsIndicesOnObjectsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let mut names: [Local<Name>; 2] = [
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<3, 3>(
                TestWithIsolate::isolate(self),
                Ptr::new(rt::literal(b"42\0")),
                NewStringType::Normal,
            )),
            Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<2, 2>(
                TestWithIsolate::isolate(self),
                Ptr::new(rt::literal(b"x\0")),
                NewStringType::Normal,
            )),
        ];
        let mut values: [Local<Value>; size_of::<[i8; 2]>()] = [
            Local::<Value>::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 42)),
            Local::<Value>::from_local_number(Number::make_i32(TestWithIsolate::isolate(self), 21)),
        ];
        let object = Object::make_with_prototype_or_null(
            TestWithIsolate::isolate(self),
            Local::from_local_primitive(null(TestWithIsolate::isolate(self))),
            names.p().cast(),
            values.p().cast(),
            arraysize!(names),
        );
        rt::scoped!(unique_ptr<PropertyIterator, default_delete<PropertyIterator>>, iterator = PropertyIterator::create(self.context(), object, true));
        while !iterator.arrow().cast::<DebugPropertyIterator>().done() {
            assert_false!(
                iterator.arrow().cast::<DebugPropertyIterator>().is_array_index(),
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
                c"iterator->is_array_index()",
                142
            );
            assert_true_2!(
                iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)),
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
                c"iterator->Advance().FromMaybe(false)",
                143
            );
        }
    }
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_OBJECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_property_iterator_test_skips_indices_on_objects_test_test_info() {
    *DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_OBJECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugPropertyIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SkipsIndicesOnObjects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 126)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 126), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 126), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugPropertyIteratorTestSkipsIndicesOnObjectsTest>(TestFactoryImpl::<DebugPropertyIteratorTestSkipsIndicesOnObjectsTest>::new_debug_property_iterator_test_skips_indices_on_objects_test())).0).release().cast())
    };
}

impl DebugPropertyIteratorTestSkipsIndicesOnObjectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_OBJECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestSkipsIndicesOnObjectsTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest),
    pub setup: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnObjectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_OBJECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestSkipsIndicesOnObjectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugPropertyIteratorTestSkipsIndicesOnObjectsTestVtable {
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
pub struct DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest {
    pub base: TestWithContext,
}

rt::derives!(DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest, base: TestWithContext);

impl DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest {
    pub unsafe fn test_body(&self) {
        rt::object!(try_catch = TryCatch::construct(TestWithIsolate::isolate(self)));
        let buffer = ArrayBuffer::make_usize(
            TestWithIsolate::isolate(self),
            (1024i32 * 1024) as usize,
            BackingStoreInitializationMode::ZeroInitialized,
        );
        let array = Uint8Array::make(Local::from_local_array_buffer(buffer), 0, (1024i32 * 1024) as usize);
        rt::scoped!(unique_ptr<PropertyIterator, default_delete<PropertyIterator>>, iterator = PropertyIterator::create(self.context(), Local::from_local_uint8_array(array), true));
        while !iterator.arrow().cast::<DebugPropertyIterator>().done() {
            assert_false!(
                iterator.arrow().cast::<DebugPropertyIterator>().is_array_index(),
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
                c"iterator->is_array_index()",
                155
            );
            assert_true_2!(
                iterator.arrow().cast::<DebugPropertyIterator>().advance().from_maybe(Ptr::to(&mut false)),
                c"../../test/unittests/debug/debug-property-iterator-unittest.cc",
                c"iterator->Advance().FromMaybe(false)",
                156
            );
        }
    }
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_TYPED_ARRAYS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_debug_property_iterator_test_skips_indices_on_typed_arrays_test_test_info() {
    *DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_TYPED_ARRAYS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DebugPropertyIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SkipsIndicesOnTypedArrays".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 147), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/debug/debug-property-iterator-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest>(TestFactoryImpl::<DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest>::new_debug_property_iterator_test_skips_indices_on_typed_arrays_test())).0).release().cast())
    };
}

impl DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_TYPED_ARRAYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTestVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub delete: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub set_up: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub tear_down: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub test_body: unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest),
    pub setup:
        unsafe fn(*mut DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEBUG_PROPERTY_ITERATOR_TEST_SKIPS_INDICES_ON_TYPED_ARRAYS_TEST_VTABLE: rt::Const<(
    rt::VTable<DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebugPropertyIteratorTestSkipsIndicesOnTypedArraysTestVtable {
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
