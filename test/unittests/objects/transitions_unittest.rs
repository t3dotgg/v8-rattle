// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/transitions-unittest.cc

use std::ptr;
use crate::include::{v8_isolate, v8_primitive};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_isolate::{CreateParams, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, null};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    FunctionCodeHandling, SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback,
    SnapshotCreator, StartupData,
};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrTransitionsTestTransitionArrayDifferentFieldNamesTest,
    UniquePtrTransitionsTestTransitionArrayFullFieldTransitionsTest,
    UniquePtrTransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest,
    UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest,
    UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest,
    UniquePtrTransitionsTestTransitionArraySimpleFieldTransitionsTest,
    UniquePtrTransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest,
    UniquePtrTransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{add_str, string};
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_eq_5, check_ge, cmp_eq_impl_tagged_tagged, v8_fatal};
use crate::src::base::strings::snprintf;
use crate::src::execution::isolate::{Isolate, disable_embedded_blob_refcounting, free_current_embedded_blob};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged, handle};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::cast;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi;
use crate::src::objects::objects::{TransitionFlag, TransitionKindFlag};
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyConstness, PropertyKind, READ_ONLY, Representation,
    property_attributes_from_int,
};
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_native_context, get_type_id_test_with_platform_with_default_platform_mixin,
};
use crate::test_::unittests::test_utils::{
    TestTransitionsAccessor, TestWithIsolate, TestWithNativeContext, TestWithPlatform,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArraySimpleFieldTransitionsTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TransitionsTestTransitionArraySimpleFieldTransitionsTest, base: TestWithNativeContext);

impl TransitionsTestTransitionArraySimpleFieldTransitionsTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let name1 = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        let name2 = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"bar")));
        let attributes = NONE;
        let map0 = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        let map1 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_direct_handle(name1),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        let map2 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_direct_handle(name2),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        check!(is_smi(map0.raw_transitions().base), c"IsSmi(map0->raw_transitions())");
        TransitionsAccessor::insert(
            isolate,
            map0,
            DirectHandle::from_direct_handle(name1),
            map1,
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
        );
        let transitions = TestTransitionsAccessor::new(isolate, map0);
        check!(transitions.is_weak_ref_encoding(), c"transitions.IsWeakRefEncoding()");
        check_eq_5!(
            map1.deref(),
            transitions.search_transition(Tagged::from_tagged(name1.deref()), PropertyKind::Data, attributes),
            c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)"
        );
        check_eq!(1, transitions.number_of_transitions(), c"1 == transitions.NumberOfTransitions()");
        let _cmp = cmp_eq_impl_tagged_tagged(name1.deref(), transitions.get_key(0));
        rt::check!(_cmp, v8_fatal, c"*name1 == transitions.GetKey(0)");
        check_eq_5!(map1.deref(), transitions.get_target(0), c"*map1 == transitions.GetTarget(0)");
        TransitionsAccessor::insert(
            isolate,
            map0,
            DirectHandle::from_direct_handle(name2),
            map2,
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
        );
        let transitions = TestTransitionsAccessor::new(isolate, map0);
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        check_eq_5!(
            map1.deref(),
            transitions.search_transition(Tagged::from_tagged(name1.deref()), PropertyKind::Data, attributes),
            c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)"
        );
        check_eq_5!(
            map2.deref(),
            transitions.search_transition(Tagged::from_tagged(name2.deref()), PropertyKind::Data, attributes),
            c"*map2 == transitions.SearchTransition(*name2, PropertyKind::kData, attributes)"
        );
        check_eq!(2, transitions.number_of_transitions(), c"2 == transitions.NumberOfTransitions()");
        for i in 0..2i32 {
            let key = transitions.get_key(i);
            let target = transitions.get_target(i);
            check!(
                (key.base.base.eq(name1.deref().base.base) && target.base.base.eq(map1.deref().base.base))
                    || (key.base.base.eq(name2.deref().base.base) && target.base.base.eq(map2.deref().base.base)),
                c"(key == *name1 && target == *map1) || (key == *name2 && target == *map2)"
            );
        }
        // DCHECK(transitions.IsSortedNoDuplicates());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TransitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArray_SimpleFieldTransitions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/transitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 34)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 34), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 34), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTransitionsTestTransitionArraySimpleFieldTransitionsTest>(TestFactoryImpl::<TransitionsTestTransitionArraySimpleFieldTransitionsTest>::new_transitions_test_transition_array_simple_field_transitions_test())).0).release().cast())
    };
}

impl TransitionsTestTransitionArraySimpleFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRANSITIONS_TEST_TRANSITION_ARRAY_SIMPLE_FIELD_TRANSITIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArraySimpleFieldTransitionsTestVtable {
    pub destroy: unsafe fn(*mut TransitionsTestTransitionArraySimpleFieldTransitionsTest),
    pub delete: unsafe fn(*mut TransitionsTestTransitionArraySimpleFieldTransitionsTest),
    pub set_up: unsafe fn(*mut TransitionsTestTransitionArraySimpleFieldTransitionsTest),
    pub tear_down: unsafe fn(*mut TransitionsTestTransitionArraySimpleFieldTransitionsTest),
    pub test_body: unsafe fn(*mut TransitionsTestTransitionArraySimpleFieldTransitionsTest),
    pub setup:
        unsafe fn(*mut TransitionsTestTransitionArraySimpleFieldTransitionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_SIMPLE_FIELD_TRANSITIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<TransitionsTestTransitionArraySimpleFieldTransitionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TransitionsTestTransitionArraySimpleFieldTransitionsTestVtable {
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
pub struct TransitionsTestTransitionArrayFullFieldTransitionsTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TransitionsTestTransitionArrayFullFieldTransitionsTest, base: TestWithNativeContext);

impl TransitionsTestTransitionArrayFullFieldTransitionsTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let name1 = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        let name2 = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"bar")));
        let attributes = NONE;
        let map0 = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        let map1 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_direct_handle(name1),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        let map2 = <DirectHandle<Map>>::from_handle(
            Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_direct_handle(name2),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        check!(is_smi(map0.raw_transitions().base), c"IsSmi(map0->raw_transitions())");
        TransitionsAccessor::insert(
            isolate,
            map0,
            DirectHandle::from_direct_handle(name1),
            map1,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        let transitions = TestTransitionsAccessor::new(isolate, map0);
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        check_eq_5!(
            map1.deref(),
            transitions.search_transition(Tagged::from_tagged(name1.deref()), PropertyKind::Data, attributes),
            c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)"
        );
        check_eq!(1, transitions.number_of_transitions(), c"1 == transitions.NumberOfTransitions()");
        let _cmp = cmp_eq_impl_tagged_tagged(name1.deref(), transitions.get_key(0));
        rt::check!(_cmp, v8_fatal, c"*name1 == transitions.GetKey(0)");
        check_eq_5!(map1.deref(), transitions.get_target(0), c"*map1 == transitions.GetTarget(0)");
        TransitionsAccessor::insert(
            isolate,
            map0,
            DirectHandle::from_direct_handle(name2),
            map2,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        let transitions = TestTransitionsAccessor::new(isolate, map0);
        check!(transitions.is_full_transition_array_encoding(), c"transitions.IsFullTransitionArrayEncoding()");
        check_eq_5!(
            map1.deref(),
            transitions.search_transition(Tagged::from_tagged(name1.deref()), PropertyKind::Data, attributes),
            c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)"
        );
        check_eq_5!(
            map2.deref(),
            transitions.search_transition(Tagged::from_tagged(name2.deref()), PropertyKind::Data, attributes),
            c"*map2 == transitions.SearchTransition(*name2, PropertyKind::kData, attributes)"
        );
        check_eq!(2, transitions.number_of_transitions(), c"2 == transitions.NumberOfTransitions()");
        for i in 0..2i32 {
            let key = transitions.get_key(i);
            let target = transitions.get_target(i);
            check!(
                (key.base.base.eq(name1.deref().base.base) && target.base.base.eq(map1.deref().base.base))
                    || (key.base.base.eq(name2.deref().base.base) && target.base.base.eq(map2.deref().base.base)),
                c"(key == *name1 && target == *map1) || (key == *name2 && target == *map2)"
            );
        }
        // DCHECK(transitions.IsSortedNoDuplicates());
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_full_field_transitions_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TransitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArray_FullFieldTransitions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/transitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 94), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTransitionsTestTransitionArrayFullFieldTransitionsTest>(TestFactoryImpl::<TransitionsTestTransitionArrayFullFieldTransitionsTest>::new_transitions_test_transition_array_full_field_transitions_test())).0).release().cast())
    };
}

impl TransitionsTestTransitionArrayFullFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRANSITIONS_TEST_TRANSITION_ARRAY_FULL_FIELD_TRANSITIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArrayFullFieldTransitionsTestVtable {
    pub destroy: unsafe fn(*mut TransitionsTestTransitionArrayFullFieldTransitionsTest),
    pub delete: unsafe fn(*mut TransitionsTestTransitionArrayFullFieldTransitionsTest),
    pub set_up: unsafe fn(*mut TransitionsTestTransitionArrayFullFieldTransitionsTest),
    pub tear_down: unsafe fn(*mut TransitionsTestTransitionArrayFullFieldTransitionsTest),
    pub test_body: unsafe fn(*mut TransitionsTestTransitionArrayFullFieldTransitionsTest),
    pub setup:
        unsafe fn(*mut TransitionsTestTransitionArrayFullFieldTransitionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_FULL_FIELD_TRANSITIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<TransitionsTestTransitionArrayFullFieldTransitionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TransitionsTestTransitionArrayFullFieldTransitionsTestVtable {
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
pub struct TransitionsTestTransitionArrayDifferentFieldNamesTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TransitionsTestTransitionArrayDifferentFieldNamesTest, base: TestWithNativeContext);

impl TransitionsTestTransitionArrayDifferentFieldNamesTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let props_count: i32 = 10;
        rt::local!(names, [Handle_2<String>; 10]);
        rt::construct_array(names.cast::<Handle_2<String>>(), rt::len(names), |e_1| {
            *e_1.m() = Handle_2::<String>::new()
        });
        rt::local!(maps, [Handle_2<Map>; 10]);
        rt::construct_array(maps.cast::<Handle_2<Map>>(), rt::len(maps), |e_2| *e_2.m() = Handle_2::<Map>::new());
        let attributes = NONE;
        let map0 = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        check!(is_smi(map0.raw_transitions().base), c"IsSmi(map0->raw_transitions())");
        for i in 0..props_count {
            rt::local!(buffer, array<i8, 64>);
            snprintf(span::from_array_mut(buffer), c"prop%d".p(), rt::va!(i));
            let name = factory.internalize_utf8_string(string_view::from_value(buffer.data_mut()));
            let map = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_handle_string(name),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            *names.cast::<Handle_2<String>>().offset(i as isize).m() = name;
            *maps.cast::<Handle_2<Map>>().offset(i as isize).m() = map;
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::from_handle_string(name),
                DirectHandle::from_handle(map),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
        }
        let transitions = TransitionsAccessor::new(isolate, map0.deref(), false);
        for i in 0..props_count {
            check_eq_5!(
                (*maps.cast::<Handle_2<Map>>().offset(i as isize)).deref(),
                transitions.search_transition(
                    Tagged::from_tagged((*names.cast::<Handle_2<String>>().offset(i as isize)).deref()),
                    PropertyKind::Data,
                    attributes
                ),
                c"*maps[i] == transitions.SearchTransition( *names[i], PropertyKind::kData, attributes)"
            );
        }
        for i in 0..props_count {
            let key = transitions.get_key(i);
            let target = transitions.get_target(i);
            for _ in 0..props_count {
                if (*names.cast::<Handle_2<String>>().offset(i as isize)).deref().base.base.eq(key.base.base) {
                    check_eq_5!(
                        (*maps.cast::<Handle_2<Map>>().offset(i as isize)).deref(),
                        target,
                        c"*maps[i] == target"
                    );
                    break;
                }
            }
        }
        // DCHECK(transitions.IsSortedNoDuplicates());
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_DIFFERENT_FIELD_NAMES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_different_field_names_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_DIFFERENT_FIELD_NAMES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TransitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArray_DifferentFieldNames".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/transitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 154)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 154), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 154), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTransitionsTestTransitionArrayDifferentFieldNamesTest>(TestFactoryImpl::<TransitionsTestTransitionArrayDifferentFieldNamesTest>::new_transitions_test_transition_array_different_field_names_test())).0).release().cast())
    };
}

impl TransitionsTestTransitionArrayDifferentFieldNamesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRANSITIONS_TEST_TRANSITION_ARRAY_DIFFERENT_FIELD_NAMES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArrayDifferentFieldNamesTestVtable {
    pub destroy: unsafe fn(*mut TransitionsTestTransitionArrayDifferentFieldNamesTest),
    pub delete: unsafe fn(*mut TransitionsTestTransitionArrayDifferentFieldNamesTest),
    pub set_up: unsafe fn(*mut TransitionsTestTransitionArrayDifferentFieldNamesTest),
    pub tear_down: unsafe fn(*mut TransitionsTestTransitionArrayDifferentFieldNamesTest),
    pub test_body: unsafe fn(*mut TransitionsTestTransitionArrayDifferentFieldNamesTest),
    pub setup:
        unsafe fn(*mut TransitionsTestTransitionArrayDifferentFieldNamesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_DIFFERENT_FIELD_NAMES_TEST_VTABLE: rt::Const<(
    rt::VTable<TransitionsTestTransitionArrayDifferentFieldNamesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TransitionsTestTransitionArrayDifferentFieldNamesTestVtable {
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
pub struct TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest, base: TestWithNativeContext);

impl TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let map0 = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        check!(is_smi(map0.raw_transitions().base), c"IsSmi(map0->raw_transitions())");
        let attrs_count = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
        rt::local!(attr_maps, [Handle_2<Map>; 8]);
        rt::construct_array(attr_maps.cast::<Handle_2<Map>>(), rt::len(attr_maps), |e_1| {
            *e_1.m() = Handle_2::<Map>::new()
        });
        let name = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        // Add transitions for same field name but different attributes.
        for i in 0..attrs_count {
            let attributes = property_attributes_from_int(i);
            let map = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_direct_handle(name),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            *attr_maps.cast::<Handle_2<Map>>().offset(i as isize).m() = map;
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::from_direct_handle(name),
                DirectHandle::from_handle(map),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
        }
        // Ensure that transitions for |name| field are valid.
        let transitions = TransitionsAccessor::new(isolate, map0.deref(), false);
        for i in 0..attrs_count {
            let attributes = property_attributes_from_int(i);
            check_eq_5!(
                (*attr_maps.cast::<Handle_2<Map>>().offset(i as isize)).deref(),
                transitions.search_transition(Tagged::from_tagged(name.deref()), PropertyKind::Data, attributes),
                c"*attr_maps[i] == transitions.SearchTransition( *name, PropertyKind::kData, attributes)"
            );
            // All transitions use the same key, so this check doesn't need to
            // care about ordering.
            let _cmp = cmp_eq_impl_tagged_tagged(name.deref(), transitions.get_key(i));
            rt::check!(_cmp, v8_fatal, c"*name == transitions.GetKey(i)");
        }
        // DCHECK(transitions.IsSortedNoDuplicates());
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_SIMPLE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_same_field_names_different_attributes_simple_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_SIMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TransitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArray_SameFieldNamesDifferentAttributesSimple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/transitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 201), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest>(TestFactoryImpl::<TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest>::new_transitions_test_transition_array_same_field_names_different_attributes_simple_test())).0).release().cast())
    };
}

impl TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_SIMPLE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTestVtable {
    pub destroy: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest),
    pub delete: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest),
    pub set_up: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest),
    pub tear_down: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest),
    pub test_body: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest),
    pub setup: unsafe fn(
        *mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTestVtable {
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
pub struct TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest, base: TestWithNativeContext);

impl TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let props_count: i32 = 10;
        rt::local!(names, [Handle_2<String>; 10]);
        rt::construct_array(names.cast::<Handle_2<String>>(), rt::len(names), |e_1| {
            *e_1.m() = Handle_2::<String>::new()
        });
        rt::local!(maps, [Handle_2<Map>; 10]);
        rt::construct_array(maps.cast::<Handle_2<Map>>(), rt::len(maps), |e_2| *e_2.m() = Handle_2::<Map>::new());
        let map0 = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        check!(is_smi(map0.raw_transitions().base), c"IsSmi(map0->raw_transitions())");
        // Some number of fields.
        for i in 0..props_count {
            rt::local!(buffer, array<i8, 64>);
            snprintf(span::from_array_mut(buffer), c"prop%d".p(), rt::va!(i));
            let name = factory.internalize_utf8_string(string_view::from_value(buffer.data_mut()));
            let map = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_handle_string(name),
                FieldType::any_with_isolate(isolate),
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            *names.cast::<Handle_2<String>>().offset(i as isize).m() = name;
            *maps.cast::<Handle_2<Map>>().offset(i as isize).m() = map;
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::from_handle_string(name),
                DirectHandle::from_handle(map),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
        }
        let attrs_count = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
        rt::local!(attr_maps, [Handle_2<Map>; 8]);
        rt::construct_array(attr_maps.cast::<Handle_2<Map>>(), rt::len(attr_maps), |e_3| {
            *e_3.m() = Handle_2::<Map>::new()
        });
        let name = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        // Add transitions for same field name but different attributes.
        for i in 0..attrs_count {
            let attributes = property_attributes_from_int(i);
            let map = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_direct_handle(name),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            *attr_maps.cast::<Handle_2<Map>>().offset(i as isize).m() = map;
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::from_direct_handle(name),
                DirectHandle::from_handle(map),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
        }
        // Ensure that transitions for |name| field are valid.
        let transitions = TransitionsAccessor::new(isolate, map0.deref(), false);
        for i in 0..attrs_count {
            let attr = property_attributes_from_int(i);
            check_eq_5!(
                (*attr_maps.cast::<Handle_2<Map>>().offset(i as isize)).deref(),
                transitions.search_transition(Tagged::from_tagged(name.deref()), PropertyKind::Data, attr),
                c"*attr_maps[i] == transitions.SearchTransition(*name, PropertyKind::kData, attr)"
            );
        }
        // Ensure that info about the other fields still valid.
        check_eq!(
            props_count + attrs_count,
            transitions.number_of_transitions(),
            c"PROPS_COUNT + ATTRS_COUNT == transitions.NumberOfTransitions()"
        );
        for i in 0..props_count + attrs_count {
            let key = transitions.get_key(i);
            let target = transitions.get_target(i);
            if key.base.base.eq(name.deref().base.base) {
                // Attributes transition.
                let attributes = target.get_last_descriptor_details().attributes();
                check_eq_5!(
                    (*attr_maps.cast::<Handle_2<Map>>().offset(attributes as i32 as isize)).deref(),
                    target,
                    c"*attr_maps[static_cast<int>(attributes)] == target"
                );
            } else {
                for j in 0..props_count {
                    if (*names.cast::<Handle_2<String>>().offset(j as isize)).deref().base.base.eq(key.base.base) {
                        check_eq_5!(
                            (*maps.cast::<Handle_2<Map>>().offset(j as isize)).deref(),
                            target,
                            c"*maps[j] == target"
                        );
                        break;
                    }
                }
            }
        }
        // DCHECK(transitions.IsSortedNoDuplicates());
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_same_field_names_different_attributes_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TransitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArray_SameFieldNamesDifferentAttributes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/transitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 241)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 241), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 241), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest>(TestFactoryImpl::<TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest>::new_transitions_test_transition_array_same_field_names_different_attributes_test())).0).release().cast())
    };
}

impl TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTestVtable {
    pub destroy: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest),
    pub delete: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest),
    pub set_up: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest),
    pub tear_down: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest),
    pub test_body: unsafe fn(*mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest),
    pub setup: unsafe fn(
        *mut TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_TEST_VTABLE: rt::Const<(
    rt::VTable<TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTestVtable {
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
pub struct TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest {
    pub base: TestWithPlatform,
}

rt::derives!(TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest, base: TestWithPlatform);

impl TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest {
    pub unsafe fn test_body(&self) {
        rt::object!(rehash_snapshot = FlagScope::<bool>::construct(V8_FLAGS.p().rehash_snapshot.p(), true));
        rt::object!(hash_seed = FlagScope::<usize>::construct(V8_FLAGS.p().hash_seed.p(), 42));
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        disable_embedded_blob_refcounting();
        let initial_size = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH - 3;
        let final_size = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH + 3;
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        let mut blob: StartupData;
        {
            rt::object!(testing_params = CreateParams::construct());
            testing_params.m().array_buffer_allocator = allocator.get();
            rt::object!(creator = SnapshotCreator::construct(testing_params));
            let isolate = creator.get_isolate();
            {
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let context = Context::make(
                    isolate,
                    Ptr::null(),
                    MaybeLocal::new(),
                    MaybeLocal::new(),
                    DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                    Ptr::null(),
                    DeserializeContextDataCallback::new(None, Ptr::null()),
                    DeserializeAPIWrapperCallback::new(None, Ptr::null()),
                );
                rt::object!(context_scope = ContextScope::construct(context));
                // Get the cached map for empty objects
                let i_isolate = isolate.cast::<Isolate>();
                let obj = Object::make(isolate);
                let first_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(
                    Utils::open_direct_handle_object(obj.deref()).map(),
                    i_isolate,
                );
                // Ensure that the transition array is empty initially.
                let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(0, transitions.number_of_transitions(), c"0 == transitions.NumberOfTransitions()");
                // DCHECK(transitions.transitions()->IsSortedNoDuplicates());
                // Insert some transitions to grow the transition array, we'll rehash
                // later using the snapshot which "shuffles" the entries in hash order.
                let null_value = Local::<Value>::from_local_primitive(null(isolate));
                rt::scoped!(LocalVector<Value>, objects = LocalVector::<Value>::new(isolate));
                for i in 0..initial_size {
                    let mut prop_name = rt::room!(string);
                    {
                        rt::temp!(t, string);
                        to_string(t.p().raw(), i);
                        add_str(prop_name.p(), c"prop_".p(), t.live());
                    }
                    let _prop_name = rt::guard(prop_name.p());
                    let name = Ptr::to(&mut v8_primitive::String::new_from_utf8(
                        isolate,
                        prop_name.c_str(),
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked();
                    let new_obj = Object::make(isolate);
                    new_obj.set(context, Local::from_local(name), null_value).check();
                    objects.push_back(Local::<Value>::from_local_object(new_obj));
                }
                context
                    .global()
                    .set(
                        context,
                        Local::from_local(
                            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                                isolate,
                                c"objects_for_transitions".p(),
                                NewStringType::Normal,
                                -1,
                            ))
                            .to_local_checked(),
                        ),
                        Local::from_local_array(Array::make_value(isolate, objects.data(), objects.size())),
                    )
                    .check();
                creator.set_default_context(
                    context,
                    SerializeInternalFieldsCallback::new(None, Ptr::null()),
                    SerializeContextDataCallback::new(None, Ptr::null()),
                    SerializeAPIWrapperCallback::new(None, Ptr::null()),
                );
                // Verify that the cached map has initial_size transitions.
                let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    initial_size,
                    transitions.number_of_transitions(),
                    c"initial_size == transitions.NumberOfTransitions()"
                );
                // DCHECK(transitions.transitions()->IsSortedNoDuplicates());
            }
            blob = creator.create_blob(FunctionCodeHandling::Clear);
            check!(blob.can_be_rehashed(), c"blob.CanBeRehashed()");
        }
        // Create a new isolate from the snapshot with rehashing enabled.
        rt::object!(hash_seed_rehash = FlagScope::<usize>::construct(V8_FLAGS.p().hash_seed.p(), 1337));
        rt::object!(testing_params = CreateParams::construct());
        testing_params.m().array_buffer_allocator = allocator.get();
        testing_params.m().snapshot_blob = blob.p();
        let isolate = v8_isolate::Isolate::make(testing_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            // Check that rehashing has been performed.
            check_eq!(
                1337,
                HashSeed::from_isolate(isolate.cast()).seed(),
                c"static_cast<uint64_t>(1337) == HashSeed(reinterpret_cast<Isolate*>(isolate)).seed()"
            );
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            check!(!context.base.is_empty(), c"!context.IsEmpty()");
            rt::object!(context_scope = ContextScope::construct(context));
            // Get the cached map for empty objects.
            let i_isolate = isolate.cast::<Isolate>();
            let obj = Object::make(isolate);
            let first_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(
                Utils::open_direct_handle_object(obj.deref()).map(),
                i_isolate,
            );
            // Verify that the cached map still has initial_size transitions.
            let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            check_eq!(
                initial_size,
                transitions.number_of_transitions(),
                c"initial_size == transitions.NumberOfTransitions()"
            );
            // DCHECK(transitions.transitions()->IsSortedNoDuplicates());
            let null_value = Local::<Value>::from_local_primitive(null(isolate));
            {
                rt::scoped!(LocalVector<Value>, objects = LocalVector::<Value>::new(isolate));
                // Insert some transitions to grow the rehashed transition array beyond
                // linear search size
                for i in initial_size..final_size {
                    let mut prop_name = rt::room!(string);
                    {
                        rt::temp!(t, string);
                        to_string(t.p().raw(), i);
                        add_str(prop_name.p(), c"prop_".p(), t.live());
                    }
                    let _prop_name = rt::guard(prop_name.p());
                    let name = Ptr::to(&mut v8_primitive::String::new_from_utf8(
                        isolate,
                        prop_name.c_str(),
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked();
                    let new_obj = Object::make(isolate);
                    new_obj.set(context, Local::from_local(name), null_value).check();
                    objects.push_back(Local::<Value>::from_local_object(new_obj));
                }
                context
                    .global()
                    .set(
                        context,
                        Local::from_local(
                            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                                isolate,
                                c"objects_for_transitions_2".p(),
                                NewStringType::Normal,
                                -1,
                            ))
                            .to_local_checked(),
                        ),
                        Local::from_local_array(Array::make_value(isolate, objects.data(), objects.size())),
                    )
                    .check();
                let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    final_size,
                    transitions.number_of_transitions(),
                    c"final_size == transitions.NumberOfTransitions()"
                );
                // DCHECK(transitions.transitions()->IsSortedNoDuplicates());
            }
            // Check existing transitions could be found after rehashing.
            rt::scoped!(LocalVector<Value>, objects = LocalVector::<Value>::new(isolate));
            for i in 0..final_size {
                let mut prop_name = rt::room!(string);
                {
                    rt::temp!(t, string);
                    to_string(t.p().raw(), i);
                    add_str(prop_name.p(), c"prop_".p(), t.live());
                }
                let _prop_name = rt::guard(prop_name.p());
                let name = Ptr::to(&mut v8_primitive::String::new_from_utf8(
                    isolate,
                    prop_name.c_str(),
                    NewStringType::Normal,
                    -1,
                ))
                .to_local_checked();
                let new_obj = Object::make(isolate);
                new_obj.set(context, Local::from_local(name), null_value).check();
                objects.push_back(Local::<Value>::from_local_object(new_obj));
            }
            context
                .global()
                .set(
                    context,
                    Local::from_local(
                        Ptr::to(&mut v8_primitive::String::new_from_utf8(
                            isolate,
                            c"objects_for_transitions_3".p(),
                            NewStringType::Normal,
                            -1,
                        ))
                        .to_local_checked(),
                    ),
                    Local::from_local_array(Array::make_value(isolate, objects.data(), objects.size())),
                )
                .check();
            let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            check_eq!(
                final_size,
                transitions.number_of_transitions(),
                c"final_size == transitions.NumberOfTransitions()"
            );
            // DCHECK(transitions.transitions()->IsSortedNoDuplicates());
        }
        isolate.dispose();
        if !blob.data.is_null() {
            rt::operator_delete_array(blob.data.cast::<rt::c_void>());
        }
        free_current_embedded_blob();
    }
}

pub static TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_INSERT_TO_BINARY_SEARCH_SIZE_AFTER_REHASHING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_transitions_uninitialized_test_transition_array_insert_to_binary_search_size_after_rehashing_test_test_info()
 {
    *TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_INSERT_TO_BINARY_SEARCH_SIZE_AFTER_REHASHING_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TransitionsUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArray_InsertToBinarySearchSizeAfterRehashing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/transitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 319)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 319), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 319), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest>(TestFactoryImpl::<TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest>::new_transitions_uninitialized_test_transition_array_insert_to_binary_search_size_after_rehashing_test())).0).release().cast())
    };
}

impl TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_INSERT_TO_BINARY_SEARCH_SIZE_AFTER_REHASHING_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTestVtable {
    pub destroy: unsafe fn(*mut TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest),
    pub delete: unsafe fn(*mut TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest),
    pub set_up: unsafe fn(*mut TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest),
    pub tear_down:
        unsafe fn(*mut TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest),
    pub test_body:
        unsafe fn(*mut TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest),
    pub setup: unsafe fn(
        *mut TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_INSERT_TO_BINARY_SEARCH_SIZE_AFTER_REHASHING_TEST_VTABLE:
    rt::Const<
        (rt::VTable<TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTestVtable>,),
    > = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTestVtable {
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
pub struct TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest {
    pub base: TestWithPlatform,
}

rt::derives!(TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest, base: TestWithPlatform);

impl TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest {
    pub unsafe fn test_body(&self) {
        rt::object!(rehash_snapshot = FlagScope::<bool>::construct(V8_FLAGS.p().rehash_snapshot.p(), true));
        rt::object!(hash_seed = FlagScope::<usize>::construct(V8_FLAGS.p().hash_seed.p(), 42));
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        disable_embedded_blob_refcounting();
        // Stay within linear search size.
        let initial_size = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2;
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        let mut blob: StartupData;
        {
            rt::object!(testing_params = CreateParams::construct());
            testing_params.m().array_buffer_allocator = allocator.get();
            rt::object!(creator = SnapshotCreator::construct(testing_params));
            let isolate = creator.get_isolate();
            {
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let context = Context::make(
                    isolate,
                    Ptr::null(),
                    MaybeLocal::new(),
                    MaybeLocal::new(),
                    DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                    Ptr::null(),
                    DeserializeContextDataCallback::new(None, Ptr::null()),
                    DeserializeAPIWrapperCallback::new(None, Ptr::null()),
                );
                rt::object!(context_scope = ContextScope::construct(context));
                let i_isolate = isolate.cast::<Isolate>();
                let obj = Object::make(isolate);
                let first_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(
                    Utils::open_direct_handle_object(obj.deref()).map(),
                    i_isolate,
                );
                let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(0, transitions.number_of_transitions(), c"0 == transitions.NumberOfTransitions()");
                // Insert transitions that will be rehashed on deserialization.
                let null_value = Local::<Value>::from_local_primitive(null(isolate));
                rt::scoped!(LocalVector<Value>, objects = LocalVector::<Value>::new(isolate));
                for i in 0..initial_size {
                    let mut prop_name = rt::room!(string);
                    {
                        rt::temp!(t, string);
                        to_string(t.p().raw(), i);
                        add_str(prop_name.p(), c"prop_".p(), t.live());
                    }
                    let _prop_name = rt::guard(prop_name.p());
                    let name = Ptr::to(&mut v8_primitive::String::new_from_utf8(
                        isolate,
                        prop_name.c_str(),
                        NewStringType::Normal,
                        -1,
                    ))
                    .to_local_checked();
                    let new_obj = Object::make(isolate);
                    new_obj.set(context, Local::from_local(name), null_value).check();
                    objects.push_back(Local::<Value>::from_local_object(new_obj));
                }
                context
                    .global()
                    .set(
                        context,
                        Local::from_local(
                            Ptr::to(&mut v8_primitive::String::new_from_utf8(
                                isolate,
                                c"objects_for_transitions".p(),
                                NewStringType::Normal,
                                -1,
                            ))
                            .to_local_checked(),
                        ),
                        Local::from_local_array(Array::make_value(isolate, objects.data(), objects.size())),
                    )
                    .check();
                creator.set_default_context(
                    context,
                    SerializeInternalFieldsCallback::new(None, Ptr::null()),
                    SerializeContextDataCallback::new(None, Ptr::null()),
                    SerializeAPIWrapperCallback::new(None, Ptr::null()),
                );
                let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    initial_size,
                    transitions.number_of_transitions(),
                    c"initial_size == transitions.NumberOfTransitions()"
                );
            }
            blob = creator.create_blob(FunctionCodeHandling::Clear);
            check!(blob.can_be_rehashed(), c"blob.CanBeRehashed()");
        }
        // Deserialize with a different hash seed to trigger rehashing.
        rt::object!(hash_seed_rehash = FlagScope::<usize>::construct(V8_FLAGS.p().hash_seed.p(), 1337));
        rt::object!(testing_params = CreateParams::construct());
        testing_params.m().array_buffer_allocator = allocator.get();
        testing_params.m().snapshot_blob = blob.p();
        let isolate = v8_isolate::Isolate::make(testing_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            check_eq!(
                1337,
                HashSeed::from_isolate(isolate.cast()).seed(),
                c"static_cast<uint64_t>(1337) == HashSeed(reinterpret_cast<Isolate*>(isolate)).seed()"
            );
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            check!(!context.base.is_empty(), c"!context.IsEmpty()");
            rt::object!(context_scope = ContextScope::construct(context));
            let i_isolate = isolate.cast::<Isolate>();
            let obj = Object::make(isolate);
            let first_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(
                Utils::open_direct_handle_object(obj.deref()).map(),
                i_isolate,
            );
            // Collect existing transition keys from the rehashed array.
            rt::local!(keys, [Handle_2<String>; (TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2) as usize]);
            rt::construct_array(keys.cast::<Handle_2<String>>(), rt::len(keys), |e_2| {
                *e_2.m() = Handle_2::<String>::new()
            });
            let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            check_eq!(
                initial_size,
                transitions.number_of_transitions(),
                c"initial_size == transitions.NumberOfTransitions()"
            );
            for i in 0..initial_size {
                *keys.cast::<Handle_2<String>>().offset(i as isize).m() =
                    handle(cast::<String, Name, _, Tagged<String>>(transitions.get_key(i)), i_isolate);
            }
            // For each existing transition, create a fresh map and re-insert it with
            // the same field name.
            for i in 0..initial_size {
                let new_map = Map::copy_with_field(
                    i_isolate,
                    first_map,
                    DirectHandle::from_handle_string(*keys.cast::<Handle_2<String>>().offset(i as isize)),
                    FieldType::any_with_isolate(i_isolate),
                    NONE,
                    PropertyConstness::Mutable,
                    Representation::tagged(),
                    TransitionFlag::OMIT_TRANSITION,
                )
                .to_handle_checked();
                TransitionsAccessor::insert(
                    i_isolate,
                    first_map,
                    DirectHandle::from_handle_string(*keys.cast::<Handle_2<String>>().offset(i as isize)),
                    DirectHandle::from_handle(new_map),
                    TransitionKindFlag::PROPERTY_TRANSITION,
                );
            }
            // Verify no duplicates were created.
            let transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            check_eq!(
                initial_size,
                transitions.number_of_transitions(),
                c"initial_size == transitions.NumberOfTransitions()"
            );
        }
        isolate.dispose();
        if !blob.data.is_null() {
            rt::operator_delete_array(blob.data.cast::<rt::c_void>());
        }
        free_current_embedded_blob();
    }
}

pub static TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_REHASH_NO_DUPLICATES_WITHIN_LINEAR_SEARCH_SIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_transitions_uninitialized_test_transition_array_rehash_no_duplicates_within_linear_search_size_test_test_info()
 {
    *TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_REHASH_NO_DUPLICATES_WITHIN_LINEAR_SEARCH_SIZE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TransitionsUninitializedTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArray_RehashNoDuplicatesWithinLinearSearchSize".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/transitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 474)).0), get_type_id_test_with_platform_with_default_platform_mixin(), SuiteApiResolver::<TestWithPlatform>::get_set_up_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 474), SuiteApiResolver::<TestWithPlatform>::get_tear_down_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 474), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest>(TestFactoryImpl::<TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest>::new_transitions_uninitialized_test_transition_array_rehash_no_duplicates_within_linear_search_size_test())).0).release().cast())
    };
}

impl TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_REHASH_NO_DUPLICATES_WITHIN_LINEAR_SEARCH_SIZE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTestVtable {
    pub destroy:
        unsafe fn(*mut TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest),
    pub delete: unsafe fn(*mut TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest),
    pub set_up: unsafe fn(*mut TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest),
    pub tear_down:
        unsafe fn(*mut TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest),
    pub test_body:
        unsafe fn(*mut TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest),
    pub setup: unsafe fn(
        *mut TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_REHASH_NO_DUPLICATES_WITHIN_LINEAR_SEARCH_SIZE_TEST_VTABLE: rt::Const<(rt::VTable<TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

/// linear_search_name should work correctly even when the underlying
/// TransitionArray is not in hash-sorted order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest {
    pub base: TestWithNativeContext,
}

rt::derives!(TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest, base: TestWithNativeContext);

impl TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        // Keep the number of transitions small to ensure linear search is used.
        let count = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2;
        let map0 = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        rt::local!(names, [Handle_2<String>; (TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2) as usize]);
        rt::construct_array(names.cast::<Handle_2<String>>(), rt::len(names), |e_1| {
            *e_1.m() = Handle_2::<String>::new()
        });
        for i in 0..count {
            rt::local!(buffer, array<i8, 64>);
            snprintf(span::from_array_mut(buffer), c"prop%d".p(), rt::va!(i));
            let name = factory.internalize_utf8_string(string_view::from_value(buffer.data_mut()));
            let next = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::from_handle_string(name),
                FieldType::any_with_isolate(isolate),
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::from_handle_string(name),
                DirectHandle::from_handle(next),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
            *names.cast::<Handle_2<String>>().offset(i as isize).m() = name;
        }
        // Sort by hash, then reverse so the array is no longer in increasing order.
        let transitions = TestTransitionsAccessor::new(isolate, map0);
        check_eq!(count, transitions.number_of_transitions(), c"kCount == transitions.NumberOfTransitions()");
        let array = transitions.transitions();
        array.sort(/* force= */ true);
        let mut i: i32 = 0;
        let mut j = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2 - 1;
        while i < j {
            let ki = array.get_key(i);
            let kj = array.get_key(j);
            let ti = array.get_raw_target(i);
            let tj = array.get_raw_target(j);
            array.set_key(i, kj);
            array.set_raw_target(i, tj);
            array.set_key(j, ki);
            array.set_raw_target(j, ti);
            i += 1;
            j -= 1;
        }
        // Verify that the array is no longer in increasing hash order.
        // Use CHECK_GE to allow for hash collisions.
        let mut i: i32 = 0;
        while i.wrapping_add(1) < count {
            check_ge!(
                array.get_key(i).hash(),
                array.get_key(i.wrapping_add(1)).hash(),
                c"array->GetKey(i)->hash() >= array->GetKey(i + 1)->hash()"
            );
            i = i.wrapping_add(1);
        }
        // Every transition must still be findable.
        let transitions = TestTransitionsAccessor::new(isolate, map0);
        let array = transitions.transitions();
        for i in 0..count {
            let mut insertion: i32 = -1;
            let idx = array.search_name_for_testing(
                Tagged::from_tagged((*names.cast::<Handle_2<String>>().offset(i as isize)).deref()),
                insertion.p(),
            );
            let _cmp = TransitionArray::NOT_FOUND != idx;
            rt::check!(_cmp, v8_fatal, c"TransitionArray::kNotFound != idx");
            let _cmp = cmp_eq_impl_tagged_tagged(
                (*names.cast::<Handle_2<String>>().offset(i as isize)).deref(),
                array.get_key(idx),
            );
            rt::check!(_cmp, v8_fatal, c"*names[i] == array->GetKey(idx)");
        }
        // Re-inserting any existing key with a fresh target must overwrite in place
        // rather than create a duplicate.
        for i in 0..count {
            let fresh = <DirectHandle<Map>>::from_handle(
                Map::copy_with_field(
                    isolate,
                    map0,
                    DirectHandle::from_handle_string(*names.cast::<Handle_2<String>>().offset(i as isize)),
                    FieldType::any_with_isolate(isolate),
                    NONE,
                    PropertyConstness::Mutable,
                    Representation::tagged(),
                    TransitionFlag::OMIT_TRANSITION,
                )
                .to_handle_checked(),
            );
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::from_handle_string(*names.cast::<Handle_2<String>>().offset(i as isize)),
                fresh,
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
            let transitions = TestTransitionsAccessor::new(isolate, map0);
            check_eq!(count, transitions.number_of_transitions(), c"kCount == transitions.NumberOfTransitions()");
        }
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_LINEAR_SEARCH_HANDLES_UNSORTED_ARRAY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_linear_search_handles_unsorted_array_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_LINEAR_SEARCH_HANDLES_UNSORTED_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TransitionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionArray_LinearSearchHandlesUnsortedArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/transitions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 591)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 591), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/objects/transitions-unittest.cc".p(), 591), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest>(TestFactoryImpl::<TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest>::new_transitions_test_transition_array_linear_search_handles_unsorted_array_test())).0).release().cast())
    };
}

impl TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRANSITIONS_TEST_TRANSITION_ARRAY_LINEAR_SEARCH_HANDLES_UNSORTED_ARRAY_TEST_VTABLE));
        // linear_search_name should work correctly even when the underlying
        // TransitionArray is not in hash-sorted order.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTestVtable {
    pub destroy: unsafe fn(*mut TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest),
    pub delete: unsafe fn(*mut TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest),
    pub set_up: unsafe fn(*mut TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest),
    pub tear_down: unsafe fn(*mut TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest),
    pub test_body: unsafe fn(*mut TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest),
    pub setup: unsafe fn(
        *mut TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_LINEAR_SEARCH_HANDLES_UNSORTED_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTestVtable {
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
