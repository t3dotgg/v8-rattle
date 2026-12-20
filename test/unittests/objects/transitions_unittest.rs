// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/transitions-unittest.cc

use crate::include::{v8_isolate, v8_primitive};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_isolate::{CreateParams, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, null};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    FunctionCodeHandling, SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback,
    SnapshotCreator, StartupData,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrTransitionsTestTransitionArrayDifferentFieldNamesTest,
    UniquePtrTransitionsTestTransitionArrayFullFieldTransitionsTest,
    UniquePtrTransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest,
    UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest,
    UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest,
    UniquePtrTransitionsTestTransitionArraySimpleFieldTransitionsTest,
    UniquePtrTransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest,
    UniquePtrTransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest, allocator,
    make_unique,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_ge_3, cmp_eq_impl_tagged_tagged, cmp_eq_impl_tagged_tagged_2, v8_fatal,
};
use crate::src::base::strings::sn_print_f;
use crate::src::copies::base::logging::cmp_ne_impl_i32;
use crate::src::execution::isolate::{Isolate, disable_embedded_blob_refcounting, free_current_embedded_blob};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::heap::factory::Factory;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::casting::cast;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::heap_object::HeapObject;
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
    TestTransitionsAccessor, WithDefaultPlatformMixinVtable, WithInternalIsolateMixinTestWithContext,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArraySimpleFieldTransitionsTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TransitionsTestTransitionArraySimpleFieldTransitionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let name1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let name2 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let attributes = NONE;
        let map0 = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        let map1 = DirectHandle::<Map>::from_handle(
            Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_direct_handle(name1),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        let map2 = DirectHandle::<Map>::from_handle(
            Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_direct_handle(name2),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        check!(is_smi(Map::raw_transitions(map0.arrow().arrow().arrow()).base), c"IsSmi(map0->raw_transitions())");
        TransitionsAccessor::insert(
            isolate,
            map0,
            DirectHandle::<Name>::from_direct_handle(name1),
            map1,
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        check!(TestTransitionsAccessor::is_weak_ref_encoding(&raw mut transitions), c"transitions.IsWeakRefEncoding()");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map1.deref(),
            TransitionsAccessor::search_transition(
                &raw mut transitions.base,
                <Tagged<Name>>::from_tagged::<String>(name1.deref()),
                PropertyKind::Data,
                attributes,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)");
        check_eq!(
            1,
            TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
            c"1 == transitions.NumberOfTransitions()"
        );
        let _cmp = cmp_eq_impl_tagged_tagged_2::<String, Name>(
            name1.deref(),
            TransitionsAccessor::get_key(&raw mut transitions.base, 0),
        );
        rt::check!(_cmp, v8_fatal, c"*name1 == transitions.GetKey(0)");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map1.deref(),
            TransitionsAccessor::get_target(&raw mut transitions.base, 0),
        );
        rt::check!(_cmp, v8_fatal, c"*map1 == transitions.GetTarget(0)");
        TransitionsAccessor::insert(
            isolate,
            map0,
            DirectHandle::<Name>::from_direct_handle(name2),
            map2,
            TransitionKindFlag::SIMPLE_PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map1.deref(),
            TransitionsAccessor::search_transition(
                &raw mut transitions.base,
                <Tagged<Name>>::from_tagged::<String>(name1.deref()),
                PropertyKind::Data,
                attributes,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map2.deref(),
            TransitionsAccessor::search_transition(
                &raw mut transitions.base,
                <Tagged<Name>>::from_tagged::<String>(name2.deref()),
                PropertyKind::Data,
                attributes,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*map2 == transitions.SearchTransition(*name2, PropertyKind::kData, attributes)");
        check_eq!(
            2,
            TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
            c"2 == transitions.NumberOfTransitions()"
        );
        for i in 0..2i32 {
            let key = TransitionsAccessor::get_key(&raw mut transitions.base, i);
            let target = TransitionsAccessor::get_target(&raw mut transitions.base, i);
            check!(
                (key.base.base.eq(name1.deref().base.base) && target.base.base.eq(map1.deref().base.base))
                    || (key.base.base.eq(name2.deref().base.base) && target.base.base.eq(map2.deref().base.base)),
                c"(key == *name1 && target == *map1) || (key == *name2 && target == *map2)"
            );
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTransitionsTestTransitionArraySimpleFieldTransitionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionArray_SimpleFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrTransitionsTestTransitionArraySimpleFieldTransitionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TransitionsTestTransitionArraySimpleFieldTransitionsTest>>(TestFactoryImplVtable::<TransitionsTestTransitionArraySimpleFieldTransitionsTest>::new_transitions_test_transition_array_simple_field_transitions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTestTransitionArraySimpleFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TRANSITIONS_TEST_TRANSITION_ARRAY_SIMPLE_FIELD_TRANSITIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TransitionsTestTransitionArraySimpleFieldTransitionsTestVtable {
        destroy: TransitionsTestTransitionArraySimpleFieldTransitionsTest::destroy,
        delete: |p0| unsafe {
            TransitionsTestTransitionArraySimpleFieldTransitionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TransitionsTestTransitionArraySimpleFieldTransitionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArrayFullFieldTransitionsTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TransitionsTestTransitionArrayFullFieldTransitionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let name1 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let name2 = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"bar".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let attributes = NONE;
        let map0 = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        let map1 = DirectHandle::<Map>::from_handle(
            Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_direct_handle(name1),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        let map2 = DirectHandle::<Map>::from_handle(
            Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_direct_handle(name2),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked(),
        );
        check!(is_smi(Map::raw_transitions(map0.arrow().arrow().arrow()).base), c"IsSmi(map0->raw_transitions())");
        TransitionsAccessor::insert(
            isolate,
            map0,
            DirectHandle::<Name>::from_direct_handle(name1),
            map1,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map1.deref(),
            TransitionsAccessor::search_transition(
                &raw mut transitions.base,
                <Tagged<Name>>::from_tagged::<String>(name1.deref()),
                PropertyKind::Data,
                attributes,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)");
        check_eq!(
            1,
            TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
            c"1 == transitions.NumberOfTransitions()"
        );
        let _cmp = cmp_eq_impl_tagged_tagged_2::<String, Name>(
            name1.deref(),
            TransitionsAccessor::get_key(&raw mut transitions.base, 0),
        );
        rt::check!(_cmp, v8_fatal, c"*name1 == transitions.GetKey(0)");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map1.deref(),
            TransitionsAccessor::get_target(&raw mut transitions.base, 0),
        );
        rt::check!(_cmp, v8_fatal, c"*map1 == transitions.GetTarget(0)");
        TransitionsAccessor::insert(
            isolate,
            map0,
            DirectHandle::<Name>::from_direct_handle(name2),
            map2,
            TransitionKindFlag::PROPERTY_TRANSITION,
        );
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        check!(
            TestTransitionsAccessor::is_full_transition_array_encoding(&raw mut transitions),
            c"transitions.IsFullTransitionArrayEncoding()"
        );
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map1.deref(),
            TransitionsAccessor::search_transition(
                &raw mut transitions.base,
                <Tagged<Name>>::from_tagged::<String>(name1.deref()),
                PropertyKind::Data,
                attributes,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*map1 == transitions.SearchTransition(*name1, PropertyKind::kData, attributes)");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map2.deref(),
            TransitionsAccessor::search_transition(
                &raw mut transitions.base,
                <Tagged<Name>>::from_tagged::<String>(name2.deref()),
                PropertyKind::Data,
                attributes,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"*map2 == transitions.SearchTransition(*name2, PropertyKind::kData, attributes)");
        check_eq!(
            2,
            TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
            c"2 == transitions.NumberOfTransitions()"
        );
        for i in 0..2i32 {
            let key = TransitionsAccessor::get_key(&raw mut transitions.base, i);
            let target = TransitionsAccessor::get_target(&raw mut transitions.base, i);
            check!(
                (key.base.base.eq(name1.deref().base.base) && target.base.base.eq(map1.deref().base.base))
                    || (key.base.base.eq(name2.deref().base.base) && target.base.base.eq(map2.deref().base.base)),
                c"(key == *name1 && target == *map1) || (key == *name2 && target == *map2)"
            );
        }
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_full_field_transitions_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_FULL_FIELD_TRANSITIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTransitionsTestTransitionArrayFullFieldTransitionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionArray_FullFieldTransitions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrTransitionsTestTransitionArrayFullFieldTransitionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TransitionsTestTransitionArrayFullFieldTransitionsTest>>(TestFactoryImplVtable::<TransitionsTestTransitionArrayFullFieldTransitionsTest>::new_transitions_test_transition_array_full_field_transitions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTestTransitionArrayFullFieldTransitionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TRANSITIONS_TEST_TRANSITION_ARRAY_FULL_FIELD_TRANSITIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TransitionsTestTransitionArrayFullFieldTransitionsTestVtable {
        destroy: TransitionsTestTransitionArrayFullFieldTransitionsTest::destroy,
        delete: |p0| unsafe {
            TransitionsTestTransitionArrayFullFieldTransitionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TransitionsTestTransitionArrayFullFieldTransitionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArrayDifferentFieldNamesTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TransitionsTestTransitionArrayDifferentFieldNamesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let props_count: i32 = 10;
        rt::local!(names, [Handle<String>; 10]);
        rt::construct_array(names as *mut Handle<String>, rt::len(names), |e_1| *e_1 = Handle::<String>::new());
        rt::local!(maps, [Handle<Map>; 10]);
        rt::construct_array(maps as *mut Handle<Map>, rt::len(maps), |e_2| *e_2 = Handle::<Map>::new());
        let attributes = NONE;
        let map0 = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        check!(is_smi(Map::raw_transitions(map0.arrow().arrow().arrow()).base), c"IsSmi(map0->raw_transitions())");
        for i in 0..props_count {
            rt::local!(buffer, array<i8, 64>);
            sn_print_f(<span<i8>>::from_array::<array<i8, 64>, 64>(buffer), c"prop%d".as_ptr(), rt::va!(i));
            let name = Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8>::from_s(array::<i8, 64>::data(buffer)),
            );
            let map = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_handle_string(name),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            *(names as *mut Handle<String>).offset(i as isize) = name;
            *(maps as *mut Handle<Map>).offset(i as isize) = map;
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::<Name>::from_handle_string(name),
                DirectHandle::<Map>::from_handle(map),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
        }
        let mut transitions = TransitionsAccessor::new(isolate, map0.deref(), false);
        for i in 0..props_count {
            let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
                (*(maps as *mut Handle<Map>).offset(i as isize)).deref(),
                TransitionsAccessor::search_transition(
                    &raw mut transitions,
                    <Tagged<Name>>::from_tagged::<String>((*(names as *mut Handle<String>).offset(i as isize)).deref()),
                    PropertyKind::Data,
                    attributes,
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"*maps[i] == transitions.SearchTransition( *names[i], PropertyKind::kData, attributes)"
            );
        }
        for i in 0..props_count {
            let key = TransitionsAccessor::get_key(&raw mut transitions, i);
            let target = TransitionsAccessor::get_target(&raw mut transitions, i);
            for _ in 0..props_count {
                if (*(names as *mut Handle<String>).offset(i as isize)).deref().base.base.eq(key.base.base) {
                    let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
                        (*(maps as *mut Handle<Map>).offset(i as isize)).deref(),
                        target,
                    );
                    rt::check!(_cmp, v8_fatal, c"*maps[i] == target");
                    break;
                }
            }
        }
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_DIFFERENT_FIELD_NAMES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_different_field_names_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_DIFFERENT_FIELD_NAMES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTransitionsTestTransitionArrayDifferentFieldNamesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionArray_DifferentFieldNames".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    154,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                154,
            ),
            UniquePtrTransitionsTestTransitionArrayDifferentFieldNamesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TransitionsTestTransitionArrayDifferentFieldNamesTest>>(TestFactoryImplVtable::<TransitionsTestTransitionArrayDifferentFieldNamesTest>::new_transitions_test_transition_array_different_field_names_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTestTransitionArrayDifferentFieldNamesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TRANSITIONS_TEST_TRANSITION_ARRAY_DIFFERENT_FIELD_NAMES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TransitionsTestTransitionArrayDifferentFieldNamesTestVtable {
        destroy: TransitionsTestTransitionArrayDifferentFieldNamesTest::destroy,
        delete: |p0| unsafe {
            TransitionsTestTransitionArrayDifferentFieldNamesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TransitionsTestTransitionArrayDifferentFieldNamesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let map0 = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        check!(is_smi(Map::raw_transitions(map0.arrow().arrow().arrow()).base), c"IsSmi(map0->raw_transitions())");
        let attrs_count = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
        rt::local!(attr_maps, [Handle<Map>; 8]);
        rt::construct_array(attr_maps as *mut Handle<Map>, rt::len(attr_maps), |e_1| *e_1 = Handle::<Map>::new());
        let name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        // Add transitions for same field name but different attributes.
        for i in 0..attrs_count {
            let attributes = property_attributes_from_int(i);
            let map = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_direct_handle(name),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            *(attr_maps as *mut Handle<Map>).offset(i as isize) = map;
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::<Name>::from_direct_handle(name),
                DirectHandle::<Map>::from_handle(map),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
        }
        // Ensure that transitions for |name| field are valid.
        let mut transitions = TransitionsAccessor::new(isolate, map0.deref(), false);
        for i in 0..attrs_count {
            let attributes = property_attributes_from_int(i);
            let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
                (*(attr_maps as *mut Handle<Map>).offset(i as isize)).deref(),
                TransitionsAccessor::search_transition(
                    &raw mut transitions,
                    <Tagged<Name>>::from_tagged::<String>(name.deref()),
                    PropertyKind::Data,
                    attributes,
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"*attr_maps[i] == transitions.SearchTransition( *name, PropertyKind::kData, attributes)"
            );
            // All transitions use the same key, so this check doesn't need to
            // care about ordering.
            let _cmp = cmp_eq_impl_tagged_tagged_2::<String, Name>(
                name.deref(),
                TransitionsAccessor::get_key(&raw mut transitions, i),
            );
            rt::check!(_cmp, v8_fatal, c"*name == transitions.GetKey(i)");
        }
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_SIMPLE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_same_field_names_different_attributes_simple_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_SIMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionArray_SameFieldNamesDifferentAttributesSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest,
                        >::new_transitions_test_transition_array_same_field_names_different_attributes_simple_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_SIMPLE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTestVtable {
        destroy: TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest::destroy,
        delete: |p0| unsafe {
            TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TransitionsTestTransitionArraySameFieldNamesDifferentAttributesSimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let props_count: i32 = 10;
        rt::local!(names, [Handle<String>; 10]);
        rt::construct_array(names as *mut Handle<String>, rt::len(names), |e_1| *e_1 = Handle::<String>::new());
        rt::local!(maps, [Handle<Map>; 10]);
        rt::construct_array(maps as *mut Handle<Map>, rt::len(maps), |e_2| *e_2 = Handle::<Map>::new());
        let map0 = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        check!(is_smi(Map::raw_transitions(map0.arrow().arrow().arrow()).base), c"IsSmi(map0->raw_transitions())");
        // Some number of fields.
        for i in 0..props_count {
            rt::local!(buffer, array<i8, 64>);
            sn_print_f(<span<i8>>::from_array::<array<i8, 64>, 64>(buffer), c"prop%d".as_ptr(), rt::va!(i));
            let name = Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8>::from_s(array::<i8, 64>::data(buffer)),
            );
            let map = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_handle_string(name),
                FieldType::any_with_isolate(isolate),
                NONE,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            *(names as *mut Handle<String>).offset(i as isize) = name;
            *(maps as *mut Handle<Map>).offset(i as isize) = map;
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::<Name>::from_handle_string(name),
                DirectHandle::<Map>::from_handle(map),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
        }
        let attrs_count = (READ_ONLY as i32 | DONT_ENUM as i32 | DONT_DELETE as i32) + 1;
        rt::local!(attr_maps, [Handle<Map>; 8]);
        rt::construct_array(attr_maps as *mut Handle<Map>, rt::len(attr_maps), |e_3| *e_3 = Handle::<Map>::new());
        let name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        // Add transitions for same field name but different attributes.
        for i in 0..attrs_count {
            let attributes = property_attributes_from_int(i);
            let map = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_direct_handle(name),
                FieldType::any_with_isolate(isolate),
                attributes,
                PropertyConstness::Mutable,
                Representation::tagged(),
                TransitionFlag::OMIT_TRANSITION,
            )
            .to_handle_checked();
            *(attr_maps as *mut Handle<Map>).offset(i as isize) = map;
            TransitionsAccessor::insert(
                isolate,
                map0,
                DirectHandle::<Name>::from_direct_handle(name),
                DirectHandle::<Map>::from_handle(map),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
        }
        // Ensure that transitions for |name| field are valid.
        let mut transitions = TransitionsAccessor::new(isolate, map0.deref(), false);
        for i in 0..attrs_count {
            let attr = property_attributes_from_int(i);
            let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
                (*(attr_maps as *mut Handle<Map>).offset(i as isize)).deref(),
                TransitionsAccessor::search_transition(
                    &raw mut transitions,
                    <Tagged<Name>>::from_tagged::<String>(name.deref()),
                    PropertyKind::Data,
                    attr,
                ),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"*attr_maps[i] == transitions.SearchTransition(*name, PropertyKind::kData, attr)"
            );
        }
        // Ensure that info about the other fields still valid.
        check_eq!(
            props_count + attrs_count,
            TransitionsAccessor::number_of_transitions(&raw mut transitions),
            c"PROPS_COUNT + ATTRS_COUNT == transitions.NumberOfTransitions()"
        );
        for i in 0..props_count + attrs_count {
            let key = TransitionsAccessor::get_key(&raw mut transitions, i);
            let target = TransitionsAccessor::get_target(&raw mut transitions, i);
            if key.base.base.eq(name.deref().base.base) {
                // Attributes transition.
                let attributes = Map::get_last_descriptor_details(target.arrow()).attributes();
                let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
                    (*(attr_maps as *mut Handle<Map>).offset(attributes as i32 as isize)).deref(),
                    target,
                );
                rt::check!(_cmp, v8_fatal, c"*attr_maps[static_cast<int>(attributes)] == target");
            } else {
                for j in 0..props_count {
                    if (*(names as *mut Handle<String>).offset(j as isize)).deref().base.base.eq(key.base.base) {
                        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
                            (*(maps as *mut Handle<Map>).offset(j as isize)).deref(),
                            target,
                        );
                        rt::check!(_cmp, v8_fatal, c"*maps[j] == target");
                        break;
                    }
                }
            }
        }
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_same_field_names_different_attributes_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionArray_SameFieldNamesDifferentAttributes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    241,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                241,
            ),
            UniquePtrTransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest>>(TestFactoryImplVtable::<TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest>::new_transitions_test_transition_array_same_field_names_different_attributes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TRANSITIONS_TEST_TRANSITION_ARRAY_SAME_FIELD_NAMES_DIFFERENT_ATTRIBUTES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTestVtable {
        destroy: TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest::destroy,
        delete: |p0| unsafe {
            TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TransitionsTestTransitionArraySameFieldNamesDifferentAttributesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(rehash_snapshot = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).rehash_snapshot, true));
        rt::object!(hash_seed = FlagScope::<usize>::construct(&raw mut (*V8_FLAGS.p()).hash_seed, 42));
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        disable_embedded_blob_refcounting();
        let initial_size = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH - 3;
        let final_size = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH + 3;
        rt::scoped!(
            UniquePtrArrayBufferAllocator,
            allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
        );
        let blob: StartupData;
        {
            rt::object!(testing_params = CreateParams::construct());
            (*testing_params).array_buffer_allocator = allocator.get();
            rt::object!(creator = SnapshotCreator::construct(testing_params));
            let isolate = SnapshotCreator::get_isolate(creator);
            {
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let context = Context::make(
                    isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                rt::object!(context_scope = ContextScope::construct(context));
                // Get the cached map for empty objects
                let i_isolate = isolate as *mut Isolate;
                let obj = Object::make(isolate);
                let first_map = direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(
                        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj)).arrow().arrow().arrow()
                            as *const HeapObject,
                    ),
                    i_isolate,
                );
                // Ensure that the transition array is empty initially.
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    0,
                    TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                    c"0 == transitions.NumberOfTransitions()"
                );
                // Insert some transitions to grow the transition array, we'll rehash
                // later using the snapshot which "shuffles" the entries in hash order.
                let null_value = Local::<Value>::from_local_primitive(null(isolate));
                rt::scoped!(LocalVector<Value>, objects = LocalVector::<Value>::new(isolate));
                for i in 0..initial_size {
                    let mut prop_name = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str_move(&raw mut prop_name, c"prop_".as_ptr(), {
                            to_string(t.p(), i);
                            t.live()
                        });
                    }
                    let _prop_name = rt::guard(&raw mut prop_name);
                    let name =
                        MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                            isolate,
                            <basic_string<i8>>::c_str(&raw const prop_name),
                            NewStringType::Normal,
                            -1,
                        ));
                    let new_obj = Object::make(isolate);
                    Object::set(
                        Local::<Object>::arrow(&raw const new_obj),
                        context,
                        Local::<Value>::from_local(name),
                        null_value,
                    )
                    .check();
                    LocalVector::<Value>::push_back(&raw mut objects, Local::<Value>::from_local_object(new_obj));
                }
                Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                    context,
                    Local::<Value>::from_local(MaybeLocal::<v8_primitive::String>::to_local_checked(
                        &mut v8_primitive::String::new_from_utf8(
                            isolate,
                            c"objects_for_transitions".as_ptr(),
                            NewStringType::Normal,
                            -1,
                        ),
                    )),
                    Local::<Value>::from_local_array(Array::make_value(
                        isolate,
                        LocalVector::<Value>::data(&raw mut objects),
                        LocalVector::<Value>::size(&raw const objects),
                    )),
                )
                .check();
                SnapshotCreator::set_default_context(
                    creator,
                    context,
                    SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                // Verify that the cached map has initial_size transitions.
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    initial_size,
                    TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                    c"initial_size == transitions.NumberOfTransitions()"
                );
            }
            blob = SnapshotCreator::create_blob(creator, FunctionCodeHandling::Clear);
            check!(StartupData::can_be_rehashed(&raw const blob), c"blob.CanBeRehashed()");
        }
        // Create a new isolate from the snapshot with rehashing enabled.
        rt::object!(hash_seed_rehash = FlagScope::<usize>::construct(&raw mut (*V8_FLAGS.p()).hash_seed, 1337));
        rt::object!(testing_params = CreateParams::construct());
        (*testing_params).array_buffer_allocator = allocator.get();
        (*testing_params).snapshot_blob = &raw const blob;
        let isolate = v8_isolate::Isolate::make(testing_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            // Check that rehashing has been performed.
            check_eq_3!(
                1337,
                HashSeed::from_isolate(isolate as *mut Isolate).seed(),
                c"static_cast<uint64_t>(1337) == HashSeed(reinterpret_cast<Isolate*>(isolate)).seed()"
            );
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            check!(!context.base.base.is_empty(), c"!context.IsEmpty()");
            rt::object!(context_scope = ContextScope::construct(context));
            // Get the cached map for empty objects.
            let i_isolate = isolate as *mut Isolate;
            let obj = Object::make(isolate);
            let first_map = direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(
                    Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj)).arrow().arrow().arrow()
                        as *const HeapObject,
                ),
                i_isolate,
            );
            // Verify that the cached map still has initial_size transitions.
            let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            check_eq!(
                initial_size,
                TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                c"initial_size == transitions.NumberOfTransitions()"
            );
            let null_value = Local::<Value>::from_local_primitive(null(isolate));
            {
                rt::scoped!(LocalVector<Value>, objects = LocalVector::<Value>::new(isolate));
                // Insert some transitions to grow the rehashed transition array beyond
                // linear search size
                for i in initial_size..final_size {
                    let mut prop_name = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str_move(&raw mut prop_name, c"prop_".as_ptr(), {
                            to_string(t.p(), i);
                            t.live()
                        });
                    }
                    let _prop_name = rt::guard(&raw mut prop_name);
                    let name =
                        MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                            isolate,
                            <basic_string<i8>>::c_str(&raw const prop_name),
                            NewStringType::Normal,
                            -1,
                        ));
                    let new_obj = Object::make(isolate);
                    Object::set(
                        Local::<Object>::arrow(&raw const new_obj),
                        context,
                        Local::<Value>::from_local(name),
                        null_value,
                    )
                    .check();
                    LocalVector::<Value>::push_back(&raw mut objects, Local::<Value>::from_local_object(new_obj));
                }
                Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                    context,
                    Local::<Value>::from_local(MaybeLocal::<v8_primitive::String>::to_local_checked(
                        &mut v8_primitive::String::new_from_utf8(
                            isolate,
                            c"objects_for_transitions_2".as_ptr(),
                            NewStringType::Normal,
                            -1,
                        ),
                    )),
                    Local::<Value>::from_local_array(Array::make_value(
                        isolate,
                        LocalVector::<Value>::data(&raw mut objects),
                        LocalVector::<Value>::size(&raw const objects),
                    )),
                )
                .check();
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    final_size,
                    TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                    c"final_size == transitions.NumberOfTransitions()"
                );
            }
            // Check existing transitions could be found after rehashing.
            {
                rt::scoped!(LocalVector<Value>, objects = LocalVector::<Value>::new(isolate));
                for i in 0..final_size {
                    let mut prop_name = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str_move(&raw mut prop_name, c"prop_".as_ptr(), {
                            to_string(t.p(), i);
                            t.live()
                        });
                    }
                    let _prop_name = rt::guard(&raw mut prop_name);
                    let name =
                        MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                            isolate,
                            <basic_string<i8>>::c_str(&raw const prop_name),
                            NewStringType::Normal,
                            -1,
                        ));
                    let new_obj = Object::make(isolate);
                    Object::set(
                        Local::<Object>::arrow(&raw const new_obj),
                        context,
                        Local::<Value>::from_local(name),
                        null_value,
                    )
                    .check();
                    LocalVector::<Value>::push_back(&raw mut objects, Local::<Value>::from_local_object(new_obj));
                }
                Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                    context,
                    Local::<Value>::from_local(MaybeLocal::<v8_primitive::String>::to_local_checked(
                        &mut v8_primitive::String::new_from_utf8(
                            isolate,
                            c"objects_for_transitions_3".as_ptr(),
                            NewStringType::Normal,
                            -1,
                        ),
                    )),
                    Local::<Value>::from_local_array(Array::make_value(
                        isolate,
                        LocalVector::<Value>::data(&raw mut objects),
                        LocalVector::<Value>::size(&raw const objects),
                    )),
                )
                .check();
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    final_size,
                    TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                    c"final_size == transitions.NumberOfTransitions()"
                );
            }
        }
        v8_isolate::Isolate::dispose(isolate);
        if !(blob.data as *mut i8).is_null() {
            rt::operator_delete(blob.data as *mut rt::c_void);
        }
        free_current_embedded_blob();
    }
}

pub static TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_INSERT_TO_BINARY_SEARCH_SIZE_AFTER_REHASHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_transitions_uninitialized_test_transition_array_insert_to_binary_search_size_after_rehashing_test_test_info()
 {
    *TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_INSERT_TO_BINARY_SEARCH_SIZE_AFTER_REHASHING_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TransitionsUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TransitionArray_InsertToBinarySearchSizeAfterRehashing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrTransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest>>(TestFactoryImplVtable::<TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest>::new_transitions_uninitialized_test_transition_array_insert_to_binary_search_size_after_rehashing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_INSERT_TO_BINARY_SEARCH_SIZE_AFTER_REHASHING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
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
    type_info: std::ptr::null(),
    slots: TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTestVtable {
        destroy: TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest::destroy,
        delete: |p0| unsafe {
            TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TransitionsUninitializedTestTransitionArrayInsertToBinarySearchSizeAfterRehashingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(rehash_snapshot = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).rehash_snapshot, true));
        rt::object!(hash_seed = FlagScope::<usize>::construct(&raw mut (*V8_FLAGS.p()).hash_seed, 42));
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        disable_embedded_blob_refcounting();
        // Stay within linear search size.
        let initial_size = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2;
        rt::scoped!(
            UniquePtrArrayBufferAllocator,
            allocator = UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator())
        );
        let blob: StartupData;
        {
            rt::object!(testing_params = CreateParams::construct());
            (*testing_params).array_buffer_allocator = allocator.get();
            rt::object!(creator = SnapshotCreator::construct(testing_params));
            let isolate = SnapshotCreator::get_isolate(creator);
            {
                let _handle_scope = rt::scoped(HandleScope::new(isolate));
                let context = Context::make(
                    isolate,
                    std::ptr::null_mut::<ExtensionConfiguration>(),
                    MaybeLocal::<ObjectTemplate>::new(),
                    MaybeLocal::<Value>::new(),
                    DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    std::ptr::null_mut::<MicrotaskQueue>(),
                    DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                rt::object!(context_scope = ContextScope::construct(context));
                let i_isolate = isolate as *mut Isolate;
                let obj = Object::make(isolate);
                let first_map = direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(
                        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj)).arrow().arrow().arrow()
                            as *const HeapObject,
                    ),
                    i_isolate,
                );
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    0,
                    TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                    c"0 == transitions.NumberOfTransitions()"
                );
                // Insert transitions that will be rehashed on deserialization.
                let null_value = Local::<Value>::from_local_primitive(null(isolate));
                rt::scoped!(LocalVector<Value>, objects = LocalVector::<Value>::new(isolate));
                for i in 0..initial_size {
                    let mut prop_name = rt::room!(basic_string<i8>);
                    {
                        rt::temp!(t, basic_string<i8>);
                        add_str_move(&raw mut prop_name, c"prop_".as_ptr(), {
                            to_string(t.p(), i);
                            t.live()
                        });
                    }
                    let _prop_name = rt::guard(&raw mut prop_name);
                    let name =
                        MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                            isolate,
                            <basic_string<i8>>::c_str(&raw const prop_name),
                            NewStringType::Normal,
                            -1,
                        ));
                    let new_obj = Object::make(isolate);
                    Object::set(
                        Local::<Object>::arrow(&raw const new_obj),
                        context,
                        Local::<Value>::from_local(name),
                        null_value,
                    )
                    .check();
                    LocalVector::<Value>::push_back(&raw mut objects, Local::<Value>::from_local_object(new_obj));
                }
                Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                    context,
                    Local::<Value>::from_local(MaybeLocal::<v8_primitive::String>::to_local_checked(
                        &mut v8_primitive::String::new_from_utf8(
                            isolate,
                            c"objects_for_transitions".as_ptr(),
                            NewStringType::Normal,
                            -1,
                        ),
                    )),
                    Local::<Value>::from_local_array(Array::make_value(
                        isolate,
                        LocalVector::<Value>::data(&raw mut objects),
                        LocalVector::<Value>::size(&raw const objects),
                    )),
                )
                .check();
                SnapshotCreator::set_default_context(
                    creator,
                    context,
                    SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                );
                let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
                check_eq!(
                    initial_size,
                    TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                    c"initial_size == transitions.NumberOfTransitions()"
                );
            }
            blob = SnapshotCreator::create_blob(creator, FunctionCodeHandling::Clear);
            check!(StartupData::can_be_rehashed(&raw const blob), c"blob.CanBeRehashed()");
        }
        // Deserialize with a different hash seed to trigger rehashing.
        rt::object!(hash_seed_rehash = FlagScope::<usize>::construct(&raw mut (*V8_FLAGS.p()).hash_seed, 1337));
        rt::object!(testing_params = CreateParams::construct());
        (*testing_params).array_buffer_allocator = allocator.get();
        (*testing_params).snapshot_blob = &raw const blob;
        let isolate = v8_isolate::Isolate::make(testing_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            check_eq_3!(
                1337,
                HashSeed::from_isolate(isolate as *mut Isolate).seed(),
                c"static_cast<uint64_t>(1337) == HashSeed(reinterpret_cast<Isolate*>(isolate)).seed()"
            );
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            check!(!context.base.base.is_empty(), c"!context.IsEmpty()");
            rt::object!(context_scope = ContextScope::construct(context));
            let i_isolate = isolate as *mut Isolate;
            let obj = Object::make(isolate);
            let first_map = direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(
                    Utils::open_direct_handle_object(Local::<Object>::deref(&raw const obj)).arrow().arrow().arrow()
                        as *const HeapObject,
                ),
                i_isolate,
            );
            // Collect existing transition keys from the rehashed array.
            rt::local!(keys, [Handle<String>; (TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2) as usize]);
            rt::construct_array(keys as *mut Handle<String>, rt::len(keys), |e_2| *e_2 = Handle::<String>::new());
            let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            check_eq!(
                initial_size,
                TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                c"initial_size == transitions.NumberOfTransitions()"
            );
            for i in 0..initial_size {
                *(keys as *mut Handle<String>).offset(i as isize) = handle::<Tagged<String>, String>(
                    cast::<Tagged<Name>, Tagged<String>, String, Name>(TransitionsAccessor::get_key(
                        &raw mut transitions.base,
                        i,
                    )),
                    i_isolate,
                );
            }
            // For each existing transition, create a fresh map and re-insert it with
            // the same field name.
            for i in 0..initial_size {
                let new_map = Map::copy_with_field(
                    i_isolate,
                    first_map,
                    DirectHandle::<Name>::from_handle_string(*(keys as *mut Handle<String>).offset(i as isize)),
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
                    DirectHandle::<Name>::from_handle_string(*(keys as *mut Handle<String>).offset(i as isize)),
                    DirectHandle::<Map>::from_handle(new_map),
                    TransitionKindFlag::PROPERTY_TRANSITION,
                );
            }
            // Verify no duplicates were created.
            let mut transitions = TestTransitionsAccessor::new(i_isolate, first_map);
            check_eq!(
                initial_size,
                TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                c"initial_size == transitions.NumberOfTransitions()"
            );
        }
        v8_isolate::Isolate::dispose(isolate);
        if !(blob.data as *mut i8).is_null() {
            rt::operator_delete(blob.data as *mut rt::c_void);
        }
        free_current_embedded_blob();
    }
}

pub static TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_REHASH_NO_DUPLICATES_WITHIN_LINEAR_SEARCH_SIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_transitions_uninitialized_test_transition_array_rehash_no_duplicates_within_linear_search_size_test_test_info()
 {
    *TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_REHASH_NO_DUPLICATES_WITHIN_LINEAR_SEARCH_SIZE_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(
            t_4,
            UniquePtrTransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest
        );
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"TransitionsUninitializedTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"TransitionArray_RehashNoDuplicatesWithinLinearSearchSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            get_type_id_test_with_platform_with_default_platform_mixin(),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                474,
            ),
            SuiteApiResolver::<WithDefaultPlatformMixinVtable<Test>>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                474,
            ),
            UniquePtrTransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest>>(TestFactoryImplVtable::<TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest>::new_transitions_uninitialized_test_transition_array_rehash_no_duplicates_within_linear_search_size_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const TRANSITIONS_UNINITIALIZED_TEST_TRANSITION_ARRAY_REHASH_NO_DUPLICATES_WITHIN_LINEAR_SEARCH_SIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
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
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTestVtable { destroy: TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest::destroy, delete: |p0| unsafe {
        TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: TransitionsUninitializedTestTransitionArrayRehashNoDuplicatesWithinLinearSearchSizeTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

/// linear_search_name should work correctly even when the underlying
/// TransitionArray is not in hash-sorted order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        // Keep the number of transitions small to ensure linear search is used.
        let count = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2;
        let map0 = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        rt::local!(names, [Handle<String>; (TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2) as usize]);
        rt::construct_array(names as *mut Handle<String>, rt::len(names), |e_1| *e_1 = Handle::<String>::new());
        for i in 0..count {
            rt::local!(buffer, array<i8, 64>);
            sn_print_f(<span<i8>>::from_array::<array<i8, 64>, 64>(buffer), c"prop%d".as_ptr(), rt::va!(i));
            let name = Factory::internalize_utf8_string(
                factory,
                basic_string_view::<i8, CharTraitsI8>::from_s(array::<i8, 64>::data(buffer)),
            );
            let next = Map::copy_with_field(
                isolate,
                map0,
                DirectHandle::<Name>::from_handle_string(name),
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
                DirectHandle::<Name>::from_handle_string(name),
                DirectHandle::<Map>::from_handle(next),
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
            *(names as *mut Handle<String>).offset(i as isize) = name;
        }
        // Sort by hash, then reverse so the array is no longer in increasing order.
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        check_eq!(
            count,
            TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
            c"kCount == transitions.NumberOfTransitions()"
        );
        let array = TestTransitionsAccessor::transitions(&raw mut transitions);
        TransitionArray::sort(array.arrow(), /* force= */ true);
        let mut i: i32 = 0;
        let mut j = TransitionArray::MAX_ELEMENTS_FOR_LINEAR_SEARCH / 2 - 1;
        while i < j {
            let ki = TransitionArray::get_key(array.arrow(), i);
            let kj = TransitionArray::get_key(array.arrow(), j);
            let ti = TransitionArray::get_raw_target(array.arrow(), i);
            let tj = TransitionArray::get_raw_target(array.arrow(), j);
            TransitionArray::set_key(array.arrow(), i, kj);
            TransitionArray::set_raw_target(array.arrow(), i, tj);
            TransitionArray::set_key(array.arrow(), j, ki);
            TransitionArray::set_raw_target(array.arrow(), j, ti);
            i += 1;
            j -= 1;
        }
        // Verify that the array is no longer in increasing hash order.
        // Use CHECK_GE to allow for hash collisions.
        let mut i: i32 = 0;
        while i.wrapping_add(1) < count {
            check_ge_3!(
                Name::hash(TransitionArray::get_key(array.arrow(), i).arrow()),
                Name::hash(TransitionArray::get_key(array.arrow(), i.wrapping_add(1)).arrow()),
                c"array->GetKey(i)->hash() >= array->GetKey(i + 1)->hash()"
            );
            i = i.wrapping_add(1);
        }
        // Every transition must still be findable.
        let mut transitions = TestTransitionsAccessor::new(isolate, map0);
        let array = TestTransitionsAccessor::transitions(&raw mut transitions);
        for i in 0..count {
            let mut insertion: i32 = -1;
            let idx = TransitionArray::search_name_for_testing(
                array.arrow(),
                <Tagged<Name>>::from_tagged::<String>((*(names as *mut Handle<String>).offset(i as isize)).deref()),
                &raw mut insertion,
            );
            let _cmp = cmp_ne_impl_i32(TransitionArray::NOT_FOUND, idx);
            rt::check!(_cmp, v8_fatal, c"TransitionArray::kNotFound != idx");
            let _cmp = cmp_eq_impl_tagged_tagged_2::<String, Name>(
                (*(names as *mut Handle<String>).offset(i as isize)).deref(),
                TransitionArray::get_key(array.arrow(), idx),
            );
            rt::check!(_cmp, v8_fatal, c"*names[i] == array->GetKey(idx)");
        }
        // Re-inserting any existing key with a fresh target must overwrite in place
        // rather than create a duplicate.
        for i in 0..count {
            let fresh = DirectHandle::<Map>::from_handle(
                Map::copy_with_field(
                    isolate,
                    map0,
                    DirectHandle::<Name>::from_handle_string(*(names as *mut Handle<String>).offset(i as isize)),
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
                DirectHandle::<Name>::from_handle_string(*(names as *mut Handle<String>).offset(i as isize)),
                fresh,
                TransitionKindFlag::PROPERTY_TRANSITION,
            );
            let mut transitions = TestTransitionsAccessor::new(isolate, map0);
            check_eq!(
                count,
                TransitionsAccessor::number_of_transitions(&raw mut transitions.base),
                c"kCount == transitions.NumberOfTransitions()"
            );
        }
    }
}

pub static TRANSITIONS_TEST_TRANSITION_ARRAY_LINEAR_SEARCH_HANDLES_UNSORTED_ARRAY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_transitions_test_transition_array_linear_search_handles_unsorted_array_test_test_info() {
    *TRANSITIONS_TEST_TRANSITION_ARRAY_LINEAR_SEARCH_HANDLES_UNSORTED_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TransitionsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionArray_LinearSearchHandlesUnsortedArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    591,
                );
                t_2.live()
            },
            get_type_id_test_with_native_context(),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                591,
            ),
            SuiteApiResolver::<WithInternalIsolateMixinTestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/transitions-unittest.cc".as_ptr(),
                591,
            ),
            UniquePtrTransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest>>(TestFactoryImplVtable::<TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest>::new_transitions_test_transition_array_linear_search_handles_unsorted_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TRANSITIONS_TEST_TRANSITION_ARRAY_LINEAR_SEARCH_HANDLES_UNSORTED_ARRAY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // linear_search_name should work correctly even when the underlying
        // TransitionArray is not in hash-sorted order.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTestVtable {
        destroy: TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest::destroy,
        delete: |p0| unsafe {
            TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TransitionsTestTransitionArrayLinearSearchHandlesUnsortedArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
