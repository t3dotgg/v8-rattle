// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/inobject-slack-tracking-unittest.cc

use crate::instance_types;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrInObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest,
    UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest,
    UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest,
    UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest,
    UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest,
    UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicTest,
    UniquePtrInObjectSlackTrackingTestJSObjectBasicNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestJSObjectBasicTest,
    UniquePtrInObjectSlackTrackingTestJSObjectComplexNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestJSObjectComplexTest, UniquePtrInObjectSlackTrackingTestLongSubclassChain1Test,
    UniquePtrInObjectSlackTrackingTestLongSubclassChain2Test, UniquePtrInObjectSlackTrackingTestLongSubclassChain3Test,
    UniquePtrInObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest,
    UniquePtrInObjectSlackTrackingTestRegress8853ClassConstructorTest,
    UniquePtrInObjectSlackTrackingTestRegress8853ClassHierarchyTest,
    UniquePtrInObjectSlackTrackingTestRegress8853FunctionConstructorTest,
    UniquePtrInObjectSlackTrackingTestSlowModeSubclassTest,
    UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest,
    UniquePtrInObjectSlackTrackingTestSubclassBasicNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassBasicTest,
    UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinTest,
    UniquePtrInObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest,
    UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest,
    UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinTest, UniquePtrInObjectSlackTrackingTestSubclassesTest,
    allocator, make_unique,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{add_str_copy, add_str_string, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_eq, check_eq_4, check_lt, cmp_eq_impl_7, cmp_eq_impl_i32, cmp_eq_impl_tagged_object_2, cmp_lt_impl,
    v8_fatal,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, is_heap_number};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::Representation;
use crate::src::objects::scope_info::VariableLookupResult;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f64;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_in_object_slack_tracking_test;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const MAX_INOBJECT_PROPERTIES: i32 = JSObject::MAX_IN_OBJECT_PROPERTIES;

pub unsafe fn open_handle(value: Local<Value>) -> Handle<JSObject> {
    let obj = Utils::open_handle_data(Local::<Value>::deref(&raw const value) as *const Data);
    cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(obj)
}

pub unsafe fn get_field_value(obj: Tagged<JSObject>, property_index: i32) -> TaggedObject {
    let index = FieldIndex::for_property_index(
        HeapObject::map(obj.arrow() as *const HeapObject),
        property_index,
        Representation::tagged(),
    );
    JSObject::raw_fast_property_at(obj.arrow(), index).base
}

pub unsafe fn get_double_field_value(obj: Tagged<JSObject>, field_index: FieldIndex) -> f64 {
    let value = JSObject::raw_fast_property_at(obj.arrow(), field_index).base;
    if is_heap_number(value) {
        HeapNumber::value(cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(value).arrow())
    } else {
        Object::number_value_object(value)
    }
}

pub unsafe fn get_double_field_value_i32(obj: Tagged<JSObject>, property_index: i32) -> f64 {
    let index = FieldIndex::for_property_index(
        HeapObject::map(obj.arrow() as *const HeapObject),
        property_index,
        Representation::tagged(),
    );
    get_double_field_value(obj, index)
}

pub unsafe fn get_class_name(ret: *mut string, class_index: i32) {
    rt::object!(os = ostringstream::construct());
    ostream::shl_i32(print_str(os as *mut ostream, c"A".as_ptr()), class_index);
    ostringstream::str(ret, os);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest {
    pub base: TestWithNativeContext,
}

impl InObjectSlackTrackingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn v8_compile(this: *mut Self, source: *const i8) -> Local<Script> {
        MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            TestWithContext::v8_context(this as *const TestWithContext),
            TestWithIsolate::new_string(this as *mut TestWithIsolate, source),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))
    }

    #[inline]
    pub unsafe fn run(this: *mut Self, script: Local<Script>) -> Local<Value> {
        let mut result = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(
            &Script::run(
                Local::<Script>::arrow(&raw const script),
                TestWithContext::v8_context(this as *const TestWithContext),
            ),
            &raw mut result,
        ) {
            return result;
        }
        Local::new()
    }

    #[inline]
    pub unsafe fn get_lexical(this: *mut Self, name: *const i8) -> DirectHandle<JSFunction> {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let str_name =
            DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(factory, string_view::from_s(name)));
        let script_contexts = DirectHandle::<ScriptContextTable>::with_object(
            Context::script_context_table(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            isolate,
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if ScriptContextTable::lookup(script_contexts.arrow().arrow().arrow(), str_name, &raw mut lookup_result) {
            let script_context = DirectHandle::<Context>::from_handle(handle::<Tagged<Context>, Context>(
                ScriptContextTable::get(script_contexts.arrow().arrow().arrow(), lookup_result.context_index),
                isolate,
            ));
            let result = Context::get_context(script_context, lookup_result.slot_index, isolate);
            return cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(result);
        }
        DirectHandle::new()
    }

    #[inline]
    pub unsafe fn get_lexical_string(this: *mut Self, name: *const string) -> DirectHandle<JSFunction> {
        Self::get_lexical(this, string::c_str(name))
    }

    #[inline]
    pub unsafe fn run_i(this: *mut Self, script: Local<Script>) -> Handle<JSObject> {
        open_handle(Self::run(this, script))
    }

    #[inline]
    pub unsafe fn compile_run_i(this: *mut Self, script: *const i8) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::from_handle(TestWithNativeContext::run_js_js_object(
            this as *mut TestWithNativeContext,
            script,
        ))
    }

    #[inline]
    pub unsafe fn is_object_shrinkable(this: *mut Self, obj: Tagged<JSObject>) -> bool {
        let filler_map = DirectHandle::<Map>::from_handle(FactoryBase::<Factory>::one_pointer_filler_map::<Isolate>(
            Isolate::factory(TestWithIsolate::i_isolate(this as *const TestWithIsolate)) as *mut FactoryBase<Factory>,
        ));
        let inobject_properties =
            Map::get_in_object_properties(HeapObject::map(obj.arrow() as *const HeapObject).arrow());
        let unused = Map::unused_property_fields(HeapObject::map(obj.arrow() as *const HeapObject).arrow());
        if unused == 0 {
            return false;
        }
        let packed_filler = MapWord::from_map(filler_map.deref()).ptr();
        for i in inobject_properties.wrapping_sub(unused)..inobject_properties {
            if packed_filler != get_field_value(obj, i).base.ptr() {
                return false;
            }
        }
        true
    }

    /// Creates class hierarchy of length matching the |hierarchy_desc| length and
    /// with the number of fields at i'th level equal to |hierarchy_desc[i]|.
    #[inline]
    pub unsafe fn create_class_hierarchy(this: *mut Self, hierarchy_desc: *const vector<i32, allocator<i32>>) {
        rt::object!(os = ostringstream::construct());
        print_str(os as *mut ostream, c"'use strict';\n\n".as_ptr());
        let n = vector::<i32, allocator<i32>>::size(hierarchy_desc) as i32;
        for cur_class in 0..n {
            ostream::shl_i32(print_str(os as *mut ostream, c"class A".as_ptr()), cur_class);
            if cur_class > 0 {
                ostream::shl_i32(print_str(os as *mut ostream, c" extends A".as_ptr()), cur_class - 1);
            }
            print_str(os as *mut ostream, c" {\n  constructor(...args) {\n".as_ptr());
            if cur_class > 0 {
                print_str(os as *mut ostream, c"    super(...args);\n".as_ptr());
            }
            let fields_count = *vector::<i32, allocator<i32>>::index(hierarchy_desc, cur_class as usize);
            for k in 0..fields_count {
                print_str(
                    ostream::shl_i32(
                        print_str(
                            ostream::shl_i32(
                                print_str(
                                    ostream::shl_i32(print_str(os as *mut ostream, c"    this.f".as_ptr()), cur_class),
                                    c"_".as_ptr(),
                                ),
                                k,
                            ),
                            c" = ".as_ptr(),
                        ),
                        k,
                    ),
                    c";\n".as_ptr(),
                );
            }
            print_str(os as *mut ostream, c"  }\n};\n\n".as_ptr());
        }
        {
            rt::temp!(t, string);
            ostringstream::str(t.p(), os);
            TestWithNativeContext::run_js(this as *mut TestWithNativeContext, string::c_str(t.live()));
        }
    }

    #[inline]
    pub unsafe fn get_new_object_script(this: *mut Self, class_name: *const string) -> Local<Script> {
        rt::object!(os = ostringstream::construct());
        print_str(print_string(print_str(os as *mut ostream, c"new ".as_ptr()), class_name), c"();".as_ptr());
        {
            rt::temp!(t, string);
            ostringstream::str(t.p(), os);
            Self::v8_compile(this, string::c_str(t.live()))
        }
    }

    /// Test that in-object slack tracking works as expected for first |n| classes
    /// in the hierarchy.
    /// This test works only for if the total property count is less than maximum
    /// in-object properties count.
    #[inline]
    pub unsafe fn test_class_hierarchy(this: *mut Self, hierarchy_desc: *const vector<i32, allocator<i32>>, n: i32) {
        let mut fields_count: i32 = 0;
        for cur_class in 0..n {
            rt::object!(string, class_name = get_class_name(cur_class));
            let fields_count_at_current_level =
                *vector::<i32, allocator<i32>>::index(hierarchy_desc, cur_class as usize);
            fields_count = fields_count.wrapping_add(fields_count_at_current_level);
            // This test is not suitable for in-object properties count overflow case.
            let _cmp = cmp_lt_impl(fields_count, MAX_INOBJECT_PROPERTIES);
            rt::check!(_cmp, v8_fatal, c"fields_count < kMaxInobjectProperties");
            // Create |class_name| objects and check slack tracking.
            let new_script = Self::get_new_object_script(this, class_name);
            let func = Self::get_lexical_string(this, class_name);
            let obj = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_script));
            check!(JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"func->has_initial_map()");
            let initial_map = DirectHandle::<Map>::with_object(
                JSFunction::initial_map(func.arrow().arrow().arrow()),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            // There must be at least some slack.
            check_lt!(
                fields_count,
                Map::get_in_object_properties(
                    HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()
                ),
                c"fields_count < obj->map()->GetInObjectProperties()"
            );
            // One instance was created.
            check_eq!(
                Map::SLACK_TRACKING_COUNTER_START - 1,
                Map::construction_counter(initial_map.arrow().arrow().arrow()),
                c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
            );
            check!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for i in 1..Map::GENEROUS_ALLOCATION_COUNT {
                check!(
                    Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_script));
                check_eq_4!(
                    Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                    Self::is_object_shrinkable(this, tmp.deref()),
                    c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
                );
                if !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()) {
                    // Turbofan can force completion of in-object slack tracking.
                    break;
                }
                check_eq!(
                    Map::SLACK_TRACKING_COUNTER_START - i - 1,
                    Map::construction_counter(initial_map.arrow().arrow().arrow()),
                    c"Map::kSlackTrackingCounterStart - i - 1 == initial_map->construction_counter()"
                );
            }
            check!(
                !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            check!(!Self::is_object_shrinkable(this, obj.deref()), c"!IsObjectShrinkable(*obj)");
            // No slack left.
            check_eq!(
                fields_count,
                Map::get_in_object_properties(
                    HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()
                ),
                c"fields_count == obj->map()->GetInObjectProperties()"
            );
        }
    }

    #[inline]
    pub unsafe fn test_subclass_chain(this: *mut Self, hierarchy_desc: *const vector<i32, allocator<i32>>) {
        Self::create_class_hierarchy(this, hierarchy_desc);
        Self::test_class_hierarchy(this, hierarchy_desc, vector::<i32, allocator<i32>>::size(hierarchy_desc) as i32);
    }

    #[inline]
    pub unsafe fn check_expected_properties(this: *mut Self, expected: i32, os: *mut ostringstream) {
        let obj: DirectHandle<HeapObject> = {
            rt::temp!(t, string);
            ostringstream::str(t.p(), os);
            DirectHandle::<HeapObject>::from_handle(TestWithNativeContext::run_js_heap_object(
                this as *mut TestWithNativeContext,
                string::c_str(t.live()),
            ))
        };
        check_eq!(
            expected,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow_heap_object().arrow()).arrow()),
            c"expected == obj->map()->GetInObjectProperties()"
        );
    }

    #[inline]
    pub unsafe fn test_subclass_builtin(
        this: *mut Self,
        subclass_name: *const i8,
        instance_type: InstanceType,
        builtin_name: *const i8,
        ctor_arguments: *const i8,
        builtin_properties_count: i32,
    ) {
        {
            rt::object!(os = ostringstream::construct());
            print_str(print_str(print_str(print_str(print_str(os as *mut ostream, c"'use strict';\nclass ".as_ptr()), subclass_name), c" extends ".as_ptr()), builtin_name), c" {\n  constructor(...args) {\n    super(...args);\n    this.a = 42;\n    this.d = 4.2;\n    this.o = this;\n  }\n};\n".as_ptr());
            {
                rt::temp!(t, string);
                ostringstream::str(t.p(), os);
                TestWithNativeContext::run_js(this as *mut TestWithNativeContext, string::c_str(t.live()));
            }
        }
        let func = Self::get_lexical(this, subclass_name);
        // Zero instances were created so far.
        check!(!JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"!func->has_initial_map()");
        let new_script: Local<Script> = {
            rt::object!(os = ostringstream::construct());
            print_str(
                print_str(
                    print_str(print_str(print_str(os as *mut ostream, c"new ".as_ptr()), subclass_name), c"(".as_ptr()),
                    ctor_arguments,
                ),
                c");".as_ptr(),
            );
            {
                rt::temp!(t, string);
                ostringstream::str(t.p(), os);
                Self::v8_compile(this, string::c_str(t.live()))
            }
        };
        Self::run_i(this, new_script);
        check!(JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"func->has_initial_map()");
        let initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = cmp_eq_impl_7(instance_type, Map::instance_type(initial_map.arrow().arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"instance_type == initial_map->instance_type()");
        // One instance of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            Map::construction_counter(initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create two instances in order to ensure that |obj|.o is a data field
        // in case of Function subclassing.
        let obj = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_script));
        // Two instances of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 2,
            Map::construction_counter(initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 2 == initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(
            builtin_properties_count.wrapping_add(5),
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"builtin_properties_count + 5 < obj->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj.deref(), builtin_properties_count));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, builtin_properties_count + 0)");
        let _cmp =
            cmp_eq_impl_f64(4.2, get_double_field_value_i32(obj.deref(), builtin_properties_count.wrapping_add(1)));
        rt::check!(_cmp, v8_fatal, c"4.2 == GetDoubleFieldValue(*obj, builtin_properties_count + 1)");
        let _cmp = cmp_eq_impl_tagged_object_2::<JSObject>(
            obj.deref(),
            get_field_value(obj.deref(), builtin_properties_count.wrapping_add(2)),
        );
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, builtin_properties_count + 2)");
        check!(Self::is_object_shrinkable(this, obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several subclass instances to complete the tracking.
        for _ in 2..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_script));
            check_eq_4!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                Self::is_object_shrinkable(this, tmp.deref()),
                c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!Self::is_object_shrinkable(this, obj.deref()), c"!IsObjectShrinkable(*obj)");
        // No slack left.
        check_eq!(
            builtin_properties_count.wrapping_add(3),
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"builtin_properties_count + 3 == obj->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_7(
            instance_type,
            Map::instance_type(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"instance_type == obj->map()->instance_type()");
    }

    #[inline]
    pub unsafe fn test_js_object_basic(this: *mut Self) {
        let source: *const i8 = c"function A() {  this.a = 42;  this.d = 4.2;  this.o = this;}".as_ptr();
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, source);
        let func = TestWithIsolate::get_global(this as *mut TestWithIsolate, c"A".as_ptr());
        // Zero instances were created so far.
        check!(!JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"!func->has_initial_map()");
        let new_a_script = Self::v8_compile(this, c"new A();".as_ptr());
        let obj = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_a_script));
        check!(JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"func->has_initial_map()");
        let initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // One instance created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            Map::construction_counter(initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(
            5,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"5 < obj->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        let _cmp = cmp_eq_impl_f64(4.2, get_double_field_value_i32(obj.deref(), 1));
        rt::check!(_cmp, v8_fatal, c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = cmp_eq_impl_tagged_object_2::<JSObject>(obj.deref(), get_field_value(obj.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, 2)");
        check!(Self::is_object_shrinkable(this, obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several objects to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_a_script));
            check_eq_4!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                Self::is_object_shrinkable(this, tmp.deref()),
                c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!Self::is_object_shrinkable(this, obj.deref()), c"!IsObjectShrinkable(*obj)");
        // No slack left.
        check_eq!(
            3,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"3 == obj->map()->GetInObjectProperties()"
        );
    }

    #[inline]
    pub unsafe fn test_js_object_complex(this: *mut Self) {
        let source: *const i8 = c"function A(n) {  if (n > 0) this.a = 42;  if (n > 1) this.d = 4.2;  if (n > 2) this.o1 = this;  if (n > 3) this.o2 = this;  if (n > 4) this.o3 = this;  if (n > 5) this.o4 = this;}".as_ptr();
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, source);
        let func = TestWithIsolate::get_global(this as *mut TestWithIsolate, c"A".as_ptr());
        // Zero instances were created so far.
        check!(!JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"!func->has_initial_map()");
        let mut obj1 = Self::compile_run_i(this, c"new A(1);".as_ptr());
        let mut obj3 = Self::compile_run_i(this, c"new A(3);".as_ptr());
        let mut obj5 = Self::compile_run_i(this, c"new A(5);".as_ptr());
        check!(JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"func->has_initial_map()");
        let initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // Three instances created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 3,
            Map::construction_counter(initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 3 == initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(
            5,
            Map::get_in_object_properties(HeapObject::map(obj3.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"5 < obj3->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj3.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj3, 0)");
        let _cmp = cmp_eq_impl_f64(4.2, get_double_field_value_i32(obj3.deref(), 1));
        rt::check!(_cmp, v8_fatal, c"4.2 == GetDoubleFieldValue(*obj3, 1)");
        let _cmp = cmp_eq_impl_tagged_object_2::<JSObject>(obj3.deref(), get_field_value(obj3.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*obj3 == GetFieldValue(*obj3, 2)");
        check!(Self::is_object_shrinkable(this, obj1.deref()), c"IsObjectShrinkable(*obj1)");
        check!(Self::is_object_shrinkable(this, obj3.deref()), c"IsObjectShrinkable(*obj3)");
        check!(Self::is_object_shrinkable(this, obj5.deref()), c"IsObjectShrinkable(*obj5)");
        // Create several objects to complete the tracking.
        for _ in 3..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"new A(3);".as_ptr());
        }
        check!(
            !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // obj1 and obj2 stays shrinkable because we don't clear unused fields.
        check!(Self::is_object_shrinkable(this, obj1.deref()), c"IsObjectShrinkable(*obj1)");
        check!(Self::is_object_shrinkable(this, obj3.deref()), c"IsObjectShrinkable(*obj3)");
        check!(!Self::is_object_shrinkable(this, obj5.deref()), c"!IsObjectShrinkable(*obj5)");
        check_eq!(
            5,
            Map::get_in_object_properties(HeapObject::map(obj1.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"5 == obj1->map()->GetInObjectProperties()"
        );
        check_eq!(
            4,
            Map::unused_property_fields(HeapObject::map(obj1.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"4 == obj1->map()->UnusedPropertyFields()"
        );
        check_eq!(
            5,
            Map::get_in_object_properties(HeapObject::map(obj3.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"5 == obj3->map()->GetInObjectProperties()"
        );
        check_eq!(
            2,
            Map::unused_property_fields(HeapObject::map(obj3.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"2 == obj3->map()->UnusedPropertyFields()"
        );
        check_eq!(
            5,
            Map::get_in_object_properties(HeapObject::map(obj5.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"5 == obj5->map()->GetInObjectProperties()"
        );
        check_eq!(
            0,
            Map::unused_property_fields(HeapObject::map(obj5.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"0 == obj5->map()->UnusedPropertyFields()"
        );
        // Since slack tracking is complete, the new objects should not be
        // shrinkable.
        obj1 = Self::compile_run_i(this, c"new A(1);".as_ptr());
        obj3 = Self::compile_run_i(this, c"new A(3);".as_ptr());
        obj5 = Self::compile_run_i(this, c"new A(5);".as_ptr());
        check!(!Self::is_object_shrinkable(this, obj1.deref()), c"!IsObjectShrinkable(*obj1)");
        check!(!Self::is_object_shrinkable(this, obj3.deref()), c"!IsObjectShrinkable(*obj3)");
        check!(!Self::is_object_shrinkable(this, obj5.deref()), c"!IsObjectShrinkable(*obj5)");
    }

    #[inline]
    pub unsafe fn test_js_generator_object_basic(this: *mut Self) {
        let source: *const i8 = c"function* A() {  var i = 0;  while(true) {    yield i++;  }};function CreateGenerator() {  var o = A();  o.a = 42;  o.d = 4.2;  o.o = o;  return o;}".as_ptr();
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, source);
        let func = TestWithIsolate::get_global(this as *mut TestWithIsolate, c"A".as_ptr());
        // Zero instances were created so far.
        check!(!JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"!func->has_initial_map()");
        let new_a_script = Self::v8_compile(this, c"CreateGenerator();".as_ptr());
        let obj = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_a_script));
        check!(JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"func->has_initial_map()");
        let initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // One instance created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            Map::construction_counter(initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(
            5,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"5 < obj->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        let _cmp = cmp_eq_impl_f64(4.2, get_double_field_value_i32(obj.deref(), 1));
        rt::check!(_cmp, v8_fatal, c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = cmp_eq_impl_tagged_object_2::<JSObject>(obj.deref(), get_field_value(obj.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, 2)");
        check!(Self::is_object_shrinkable(this, obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several objects to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_a_script));
            check_eq_4!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                Self::is_object_shrinkable(this, tmp.deref()),
                c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!Self::is_object_shrinkable(this, obj.deref()), c"!IsObjectShrinkable(*obj)");
        // No slack left.
        check_eq!(
            3,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"3 == obj->map()->GetInObjectProperties()"
        );
    }

    #[inline]
    pub unsafe fn test_subclass_basic_no_base_class_instances(this: *mut Self) {
        // Check that base class' and subclass' slack tracking do not interfere with
        // each other.
        // In this test we never create base class instances.

        let source: *const i8 = c"'use strict';class A {  constructor(...args) {    this.aa = 42;    this.ad = 4.2;    this.ao = this;  }};class B extends A {  constructor(...args) {    super(...args);    this.ba = 142;    this.bd = 14.2;    this.bo = this;  }};".as_ptr();
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, source);
        let a_func = Self::get_lexical(this, c"A".as_ptr());
        let b_func = Self::get_lexical(this, c"B".as_ptr());
        // Zero instances were created so far.
        check!(!JSFunction::has_initial_map(a_func.arrow().arrow().arrow()), c"!a_func->has_initial_map()");
        check!(!JSFunction::has_initial_map(b_func.arrow().arrow().arrow()), c"!b_func->has_initial_map()");
        let new_b_script = Self::v8_compile(this, c"new B();".as_ptr());
        let obj = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_b_script));
        check!(JSFunction::has_initial_map(a_func.arrow().arrow().arrow()), c"a_func->has_initial_map()");
        let a_initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(a_func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        check!(JSFunction::has_initial_map(b_func.arrow().arrow().arrow()), c"b_func->has_initial_map()");
        let b_initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(b_func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // Zero instances of A created.
        let _cmp = cmp_eq_impl_i32(
            Map::SLACK_TRACKING_COUNTER_START,
            Map::construction_counter(a_initial_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"Map::kSlackTrackingCounterStart == a_initial_map->construction_counter()");
        check!(
            Map::is_inobject_slack_tracking_in_progress(a_initial_map.arrow().arrow().arrow()),
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // One instance of B created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            Map::construction_counter(b_initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 1 == b_initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(b_initial_map.arrow().arrow().arrow()),
            c"b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        check_lt!(
            10,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"10 < obj->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(obj.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        let _cmp = cmp_eq_impl_f64(4.2, get_double_field_value_i32(obj.deref(), 1));
        rt::check!(_cmp, v8_fatal, c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = cmp_eq_impl_tagged_object_2::<JSObject>(obj.deref(), get_field_value(obj.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, 2)");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(142), get_field_value(obj.deref(), 3));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(142) == GetFieldValue(*obj, 3)");
        let _cmp = cmp_eq_impl_f64(14.2, get_double_field_value_i32(obj.deref(), 4));
        rt::check!(_cmp, v8_fatal, c"14.2 == GetDoubleFieldValue(*obj, 4)");
        let _cmp = cmp_eq_impl_tagged_object_2::<JSObject>(obj.deref(), get_field_value(obj.deref(), 5));
        rt::check!(_cmp, v8_fatal, c"*obj == GetFieldValue(*obj, 5)");
        check!(Self::is_object_shrinkable(this, obj.deref()), c"IsObjectShrinkable(*obj)");
        // Create several subclass instances to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                Map::is_inobject_slack_tracking_in_progress(b_initial_map.arrow().arrow().arrow()),
                c"b_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_b_script));
            check_eq_4!(
                Map::is_inobject_slack_tracking_in_progress(b_initial_map.arrow().arrow().arrow()),
                Self::is_object_shrinkable(this, tmp.deref()),
                c"b_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !Map::is_inobject_slack_tracking_in_progress(b_initial_map.arrow().arrow().arrow()),
            c"!b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!Self::is_object_shrinkable(this, obj.deref()), c"!IsObjectShrinkable(*obj)");
        // Zero instances of A created.
        let _cmp = cmp_eq_impl_i32(
            Map::SLACK_TRACKING_COUNTER_START,
            Map::construction_counter(a_initial_map.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"Map::kSlackTrackingCounterStart == a_initial_map->construction_counter()");
        check!(
            Map::is_inobject_slack_tracking_in_progress(a_initial_map.arrow().arrow().arrow()),
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // No slack left.
        check_eq!(
            6,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"6 == obj->map()->GetInObjectProperties()"
        );
    }

    #[inline]
    pub unsafe fn test_subclass_basic(this: *mut Self) {
        // Check that base class' and subclass' slack tracking do not interfere with
        // each other.
        // In this test we first create enough base class instances to complete
        // the slack tracking and then proceed creating subclass instances.

        let source: *const i8 = c"'use strict';class A {  constructor(...args) {    this.aa = 42;    this.ad = 4.2;    this.ao = this;  }};class B extends A {  constructor(...args) {    super(...args);    this.ba = 142;    this.bd = 14.2;    this.bo = this;  }};".as_ptr();
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, source);
        let a_func = Self::get_lexical(this, c"A".as_ptr());
        let b_func = Self::get_lexical(this, c"B".as_ptr());
        // Zero instances were created so far.
        check!(!JSFunction::has_initial_map(a_func.arrow().arrow().arrow()), c"!a_func->has_initial_map()");
        check!(!JSFunction::has_initial_map(b_func.arrow().arrow().arrow()), c"!b_func->has_initial_map()");
        let new_a_script = Self::v8_compile(this, c"new A();".as_ptr());
        let new_b_script = Self::v8_compile(this, c"new B();".as_ptr());
        let a_obj = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_a_script));
        let b_obj = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_b_script));
        check!(JSFunction::has_initial_map(a_func.arrow().arrow().arrow()), c"a_func->has_initial_map()");
        let a_initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(a_func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        check!(JSFunction::has_initial_map(b_func.arrow().arrow().arrow()), c"b_func->has_initial_map()");
        let b_initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(b_func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        // One instance of a base class created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            Map::construction_counter(a_initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 1 == a_initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(a_initial_map.arrow().arrow().arrow()),
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // One instance of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            Map::construction_counter(b_initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 1 == b_initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(b_initial_map.arrow().arrow().arrow()),
            c"b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create several base class instances to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                Map::is_inobject_slack_tracking_in_progress(a_initial_map.arrow().arrow().arrow()),
                c"a_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_a_script));
            check_eq_4!(
                Map::is_inobject_slack_tracking_in_progress(a_initial_map.arrow().arrow().arrow()),
                Self::is_object_shrinkable(this, tmp.deref()),
                c"a_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !Map::is_inobject_slack_tracking_in_progress(a_initial_map.arrow().arrow().arrow()),
            c"!a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!Self::is_object_shrinkable(this, a_obj.deref()), c"!IsObjectShrinkable(*a_obj)");
        // No slack left.
        check_eq!(
            3,
            Map::get_in_object_properties(HeapObject::map(a_obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"3 == a_obj->map()->GetInObjectProperties()"
        );
        // There must be at least some slack.
        check_lt!(
            10,
            Map::get_in_object_properties(HeapObject::map(b_obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"10 < b_obj->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(42), get_field_value(b_obj.deref(), 0));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(42) == GetFieldValue(*b_obj, 0)");
        let _cmp = cmp_eq_impl_f64(4.2, get_double_field_value_i32(b_obj.deref(), 1));
        rt::check!(_cmp, v8_fatal, c"4.2 == GetDoubleFieldValue(*b_obj, 1)");
        let _cmp = cmp_eq_impl_tagged_object_2::<JSObject>(b_obj.deref(), get_field_value(b_obj.deref(), 2));
        rt::check!(_cmp, v8_fatal, c"*b_obj == GetFieldValue(*b_obj, 2)");
        let _cmp = cmp_eq_impl_smi_object(Smi::from_int(142), get_field_value(b_obj.deref(), 3));
        rt::check!(_cmp, v8_fatal, c"Smi::FromInt(142) == GetFieldValue(*b_obj, 3)");
        let _cmp = cmp_eq_impl_f64(14.2, get_double_field_value_i32(b_obj.deref(), 4));
        rt::check!(_cmp, v8_fatal, c"14.2 == GetDoubleFieldValue(*b_obj, 4)");
        let _cmp = cmp_eq_impl_tagged_object_2::<JSObject>(b_obj.deref(), get_field_value(b_obj.deref(), 5));
        rt::check!(_cmp, v8_fatal, c"*b_obj == GetFieldValue(*b_obj, 5)");
        check!(Self::is_object_shrinkable(this, b_obj.deref()), c"IsObjectShrinkable(*b_obj)");
        // Create several subclass instances to complete the tracking.
        for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                Map::is_inobject_slack_tracking_in_progress(b_initial_map.arrow().arrow().arrow()),
                c"b_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::from_handle(Self::run_i(this, new_b_script));
            check_eq_4!(
                Map::is_inobject_slack_tracking_in_progress(b_initial_map.arrow().arrow().arrow()),
                Self::is_object_shrinkable(this, tmp.deref()),
                c"b_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !Map::is_inobject_slack_tracking_in_progress(b_initial_map.arrow().arrow().arrow()),
            c"!b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(!Self::is_object_shrinkable(this, b_obj.deref()), c"!IsObjectShrinkable(*b_obj)");
        // No slack left.
        check_eq!(
            6,
            Map::get_in_object_properties(HeapObject::map(b_obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"6 == b_obj->map()->GetInObjectProperties()"
        );
    }

    #[inline]
    pub unsafe fn test_subclass_object_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            c"Object".as_ptr(),
            c"true".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            c"Object".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A3".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            c"Object".as_ptr(),
            c"'some string'".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_function_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            c"Function".as_ptr(),
            c"'return 153;'".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            c"Function".as_ptr(),
            c"'this.a = 44;'".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_boolean_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Boolean".as_ptr(),
            c"true".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Boolean".as_ptr(),
            c"false".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_error_builtin(this: *mut Self) {
        let first_field: i32 = 3;
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"Error".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::test_subclass_builtin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"EvalError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::test_subclass_builtin(
            this,
            c"A3".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"RangeError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::test_subclass_builtin(
            this,
            c"A4".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"ReferenceError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::test_subclass_builtin(
            this,
            c"A5".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"SyntaxError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::test_subclass_builtin(
            this,
            c"A6".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"TypeError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::test_subclass_builtin(
            this,
            c"A7".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"URIError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_number_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Number".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Number".as_ptr(),
            c"4.2".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_date_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_DATE_TYPE,
            c"Date".as_ptr(),
            c"123456789".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_string_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"String".as_ptr(),
            c"'some string'".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"String".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_regexp_builtin(this: *mut Self) {
        let first_field: i32 = 1;
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_REG_EXP_TYPE,
            c"RegExp".as_ptr(),
            c"'o(..)h', 'g'".as_ptr(),
            first_field,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_array_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_ARRAY_TYPE,
            c"Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_typed_array_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"AUint8".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint8Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AInt8".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Int8Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AUint16".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint16Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AInt16".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Int16Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AUint32".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint32Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AInt32".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Int32Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"ABigUint64".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"BigUint64Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"ABigInt64".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"BigInt64Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AUint8Clamped".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint8ClampedArray".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AFloat32".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float32Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AFloat64".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float64Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"AFloat16".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float16Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_collection_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_SET_TYPE,
            c"Set".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_MAP_TYPE,
            c"Map".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A3".as_ptr(),
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A4".as_ptr(),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_array_buffer_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_ARRAY_BUFFER_TYPE,
            c"ArrayBuffer".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::test_subclass_builtin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE,
            c"DataView".as_ptr(),
            c"new ArrayBuffer(42)".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn test_subclass_promise_builtin(this: *mut Self) {
        Self::test_subclass_builtin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_PROMISE_TYPE,
            c"Promise".as_ptr(),
            c"function(resolve, reject) { resolve('ok'); }".as_ptr(),
            0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_VTABLE: rt::Const<(rt::VTable<InObjectSlackTrackingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InObjectSlackTrackingTestVtable {
            destroy: InObjectSlackTrackingTest::destroy,
            delete: |p0| unsafe {
                InObjectSlackTrackingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectBasicTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestJSObjectBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_js_object_basic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSObjectBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 724)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 724), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 724), UniquePtrInObjectSlackTrackingTestJSObjectBasicTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestJSObjectBasicTest>, UniquePtrInObjectSlackTrackingTestJSObjectBasicTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSObjectBasicTest>::new_in_object_slack_tracking_test_js_object_basic_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestJSObjectBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectBasicTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSObjectBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestJSObjectBasicTestVtable {
        destroy: InObjectSlackTrackingTestJSObjectBasicTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestJSObjectBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestJSObjectBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_js_object_basic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_object_basic_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSObjectBasicNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 726)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 726), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 726), UniquePtrInObjectSlackTrackingTestJSObjectBasicNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestJSObjectBasicNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest>::new_in_object_slack_tracking_test_js_object_basic_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectBasicNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_BASIC_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSObjectBasicNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestJSObjectBasicNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestJSObjectBasicNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectComplexTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestJSObjectComplexTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_js_object_complex(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_object_complex_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSObjectComplex".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 732)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 732), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 732), UniquePtrInObjectSlackTrackingTestJSObjectComplexTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestJSObjectComplexTest>, UniquePtrInObjectSlackTrackingTestJSObjectComplexTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSObjectComplexTest>::new_in_object_slack_tracking_test_js_object_complex_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestJSObjectComplexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectComplexTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSObjectComplexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestJSObjectComplexTestVtable {
        destroy: InObjectSlackTrackingTestJSObjectComplexTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestJSObjectComplexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestJSObjectComplexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_js_object_complex(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_object_complex_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSObjectComplexNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 734)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 734), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 734), UniquePtrInObjectSlackTrackingTestJSObjectComplexNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestJSObjectComplexNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest>::new_in_object_slack_tracking_test_js_object_complex_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSObjectComplexNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_OBJECT_COMPLEX_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSObjectComplexNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestJSObjectComplexNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestJSObjectComplexNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSGeneratorObjectBasicTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestJSGeneratorObjectBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_js_generator_object_basic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_generator_object_basic_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"JSGeneratorObjectBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                740,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                740,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                740,
            ),
            UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InObjectSlackTrackingTestJSGeneratorObjectBasicTest>,
                    UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicTest,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTestJSGeneratorObjectBasicTest,
                >::new_in_object_slack_tracking_test_js_generator_object_basic_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestJSGeneratorObjectBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSGeneratorObjectBasicTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSGeneratorObjectBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestJSGeneratorObjectBasicTestVtable {
        destroy: InObjectSlackTrackingTestJSGeneratorObjectBasicTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestJSGeneratorObjectBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestJSGeneratorObjectBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_js_generator_object_basic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_js_generator_object_basic_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"JSGeneratorObjectBasicNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 744)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 744), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 744), UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest>::new_in_object_slack_tracking_test_js_generator_object_basic_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_JS_GENERATOR_OBJECT_BASIC_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestJSGeneratorObjectBasicNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_basic_no_base_class_instances(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_basic_no_base_class_instances_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassBasicNoBaseClassInstances".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 750)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 750), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 750), UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest>, UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest>::new_in_object_slack_tracking_test_subclass_basic_no_base_class_instances_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTestVtable {
        destroy: InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_basic_no_base_class_instances(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_basic_no_base_class_instances_no_inline_new_test_test_info()
{
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassBasicNoBaseClassInstancesNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 755)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 755), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 755), UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_basic_no_base_class_instances_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_BASE_CLASS_INSTANCES_NO_INLINE_NEW_TEST_VTABLE: rt::Const<
    (rt::VTable<InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassBasicNoBaseClassInstancesNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_basic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_basic_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 761)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 761), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 761), UniquePtrInObjectSlackTrackingTestSubclassBasicTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassBasicTest>, UniquePtrInObjectSlackTrackingTestSubclassBasicTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBasicTest>::new_in_object_slack_tracking_test_subclass_basic_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBasicTestVtable {
        destroy: InObjectSlackTrackingTestSubclassBasicTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassBasicNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_basic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_basic_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassBasicNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                763,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                763,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                763,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassBasicNoInlineNewTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InObjectSlackTrackingTestSubclassBasicNoInlineNewTest>,
                    UniquePtrInObjectSlackTrackingTestSubclassBasicNoInlineNewTest,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTestSubclassBasicNoInlineNewTest,
                >::new_in_object_slack_tracking_test_subclass_basic_no_inline_new_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassBasicNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBasicNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassBasicNoInlineNewTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BASIC_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBasicNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBasicNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassBasicNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassBasicNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassBasicNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassesTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 50);
        vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 128);
        InObjectSlackTrackingTest::test_subclass_chain(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASSES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclasses_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASSES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Subclasses".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 769)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 769), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 769), UniquePtrInObjectSlackTrackingTestSubclassesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassesTest>, UniquePtrInObjectSlackTrackingTestSubclassesTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassesTest>::new_in_object_slack_tracking_test_subclasses_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASSES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassesTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASSES_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassesTestVtable {
        destroy: InObjectSlackTrackingTestSubclassesTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain1Test {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestLongSubclassChain1Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        for i in 0..7i32 {
            vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, i * 10);
        }
        InObjectSlackTrackingTest::test_subclass_chain(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_long_subclass_chain1_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LongSubclassChain1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 776)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 776), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 776), UniquePtrInObjectSlackTrackingTestLongSubclassChain1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestLongSubclassChain1Test>, UniquePtrInObjectSlackTrackingTestLongSubclassChain1Test>(TestFactoryImpl::<InObjectSlackTrackingTestLongSubclassChain1Test>::new_in_object_slack_tracking_test_long_subclass_chain1_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestLongSubclassChain1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain1TestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN1_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestLongSubclassChain1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestLongSubclassChain1TestVtable {
        destroy: InObjectSlackTrackingTestLongSubclassChain1Test::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestLongSubclassChain1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestLongSubclassChain1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain2Test {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestLongSubclassChain2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 10);
        for _ in 0..42i32 {
            vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 0);
        }
        vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 230);
        InObjectSlackTrackingTest::test_subclass_chain(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_long_subclass_chain2_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LongSubclassChain2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 784)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 784), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 784), UniquePtrInObjectSlackTrackingTestLongSubclassChain2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestLongSubclassChain2Test>, UniquePtrInObjectSlackTrackingTestLongSubclassChain2Test>(TestFactoryImpl::<InObjectSlackTrackingTestLongSubclassChain2Test>::new_in_object_slack_tracking_test_long_subclass_chain2_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestLongSubclassChain2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain2TestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN2_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestLongSubclassChain2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestLongSubclassChain2TestVtable {
        destroy: InObjectSlackTrackingTestLongSubclassChain2Test::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestLongSubclassChain2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestLongSubclassChain2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain3Test {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestLongSubclassChain3Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        for _ in 0..42i32 {
            vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 5);
        }
        InObjectSlackTrackingTest::test_subclass_chain(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN3_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_long_subclass_chain3_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN3_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LongSubclassChain3".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 794)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 794), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 794), UniquePtrInObjectSlackTrackingTestLongSubclassChain3Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestLongSubclassChain3Test>, UniquePtrInObjectSlackTrackingTestLongSubclassChain3Test>(TestFactoryImpl::<InObjectSlackTrackingTestLongSubclassChain3Test>::new_in_object_slack_tracking_test_long_subclass_chain3_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestLongSubclassChain3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN3_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestLongSubclassChain3TestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestLongSubclassChain3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_LONG_SUBCLASS_CHAIN3_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestLongSubclassChain3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestLongSubclassChain3TestVtable {
        destroy: InObjectSlackTrackingTestLongSubclassChain3Test::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestLongSubclassChain3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestLongSubclassChain3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        let no_overflow_count: i32 = 5;
        for _ in 0..no_overflow_count {
            vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 50);
        }
        // In this class we are going to have properties in the backing store.
        vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 100);
        InObjectSlackTrackingTest::create_class_hierarchy(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
        );
        // For the last class in the hierarchy we need different checks.
        {
            let cur_class = no_overflow_count;
            rt::object!(string, class_name = get_class_name(cur_class));
            // Create |class_name| objects and check slack tracking.
            let new_script =
                InObjectSlackTrackingTest::get_new_object_script(this as *mut InObjectSlackTrackingTest, class_name);
            let func =
                InObjectSlackTrackingTest::get_lexical_string(this as *mut InObjectSlackTrackingTest, class_name);
            let obj = DirectHandle::<JSObject>::from_handle(InObjectSlackTrackingTest::run_i(
                this as *mut InObjectSlackTrackingTest,
                new_script,
            ));
            check!(JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"func->has_initial_map()");
            let initial_map = DirectHandle::<Map>::with_object(
                JSFunction::initial_map(func.arrow().arrow().arrow()),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            // There must be no slack left.
            let _cmp = cmp_eq_impl_i32(
                JSObject::MAX_INSTANCE_SIZE,
                Map::instance_size(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"JSObject::kMaxInstanceSize == obj->map()->instance_size()");
            let _cmp = cmp_eq_impl_i32(
                MAX_INOBJECT_PROPERTIES,
                Map::get_in_object_properties(
                    HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow(),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"kMaxInobjectProperties == obj->map()->GetInObjectProperties()");
            // One instance was created.
            check_eq!(
                Map::SLACK_TRACKING_COUNTER_START - 1,
                Map::construction_counter(initial_map.arrow().arrow().arrow()),
                c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
            );
            check!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
                check!(
                    Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = DirectHandle::<JSObject>::from_handle(InObjectSlackTrackingTest::run_i(
                    this as *mut InObjectSlackTrackingTest,
                    new_script,
                ));
                check!(
                    !InObjectSlackTrackingTest::is_object_shrinkable(
                        this as *mut InObjectSlackTrackingTest,
                        tmp.deref()
                    ),
                    c"!IsObjectShrinkable(*tmp)"
                );
            }
            check!(
                !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            check!(
                !InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
                c"!IsObjectShrinkable(*obj)"
            );
            // No slack left.
            let _cmp = cmp_eq_impl_i32(
                MAX_INOBJECT_PROPERTIES,
                Map::get_in_object_properties(
                    HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow(),
                ),
            );
            rt::check!(_cmp, v8_fatal, c"kMaxInobjectProperties == obj->map()->GetInObjectProperties()");
        }
        // The other classes in the hierarchy are not affected.
        InObjectSlackTrackingTest::test_class_hierarchy(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
            no_overflow_count,
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INOBJECT_PROPETIES_COUNT_OVERFLOW_IN_SUBCLASS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_inobject_propeties_count_overflow_in_subclass_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_INOBJECT_PROPETIES_COUNT_OVERFLOW_IN_SUBCLASS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InobjectPropetiesCountOverflowInSubclass".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 802)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 802), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 802), UniquePtrInObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest>, UniquePtrInObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest>(TestFactoryImpl::<InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest>::new_in_object_slack_tracking_test_inobject_propeties_count_overflow_in_subclass_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_INOBJECT_PROPETIES_COUNT_OVERFLOW_IN_SUBCLASS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INOBJECT_PROPETIES_COUNT_OVERFLOW_IN_SUBCLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTestVtable {
        destroy: InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestInobjectPropetiesCountOverflowInSubclassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(os = ostringstream::construct());
        // An index key does not require space in the property backing store.
        // Allocate for non-index key.
        // Do not allocate for index key.
        // Do not allocate for index key.
        print_str(os as *mut ostream, c"(function() {\n  function f() {\n    var o = {\n      '-1': 42,\n      1: 42,\n      '2': 42\n    };\n    return o;\n  }\n\n  return f();\n} )();".as_ptr());
        InObjectSlackTrackingTest::check_expected_properties(this as *mut InObjectSlackTrackingTest, 1, os);
        // Avoid over-/under-allocation for computed property names.
        // Do not allocate for index key.
        // Do not allocate for index key.
        // Allocate for property with computed name.
        // Do not allocate for index key.
        // Do not allocate for index key.
        print_str(os as *mut ostream, c"(function() {\n  'use strict';\n  function f(x) {\n    var o = {\n      1: 42,\n      '2': 42,\n      [x]: 42,\n      3: 42,\n      '4': 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        InObjectSlackTrackingTest::check_expected_properties(this as *mut InObjectSlackTrackingTest, 1, os);
        // Conversion to index key.
        // Do not allocate for index key.
        // Do not allocate for index key.
        // Allocate for property with computed name.
        // Do not allocate for index key.
        // Do not allocate for index key.
        print_str(os as *mut ostream, c"(function() {\n  function f(x) {\n    var o = {\n      1: 42,\n      '2': 42,\n      [x]: 42,\n      3: 42,\n      get 12() {}\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        InObjectSlackTrackingTest::check_expected_properties(this as *mut InObjectSlackTrackingTest, 1, os);
        print_str(
            os as *mut ostream,
            c"(function() {\n  function f() {\n    var o = {};\n    return o;\n  }\n\n  return f();\n} )();".as_ptr(),
        );
        // Empty objects have slack for 4 properties.
        InObjectSlackTrackingTest::check_expected_properties(this as *mut InObjectSlackTrackingTest, 4, os);
        // Allocate for constant property.
        // Allocate for property with computed name.
        // Allocate for constant property.
        print_str(os as *mut ostream, c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      [x]: 42,\n      b: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        InObjectSlackTrackingTest::check_expected_properties(this as *mut InObjectSlackTrackingTest, 3, os);
        // Allocate for constant property.
        // Do not allocate for __proto__.
        // Allocate for property with computed name.
        print_str(os as *mut ostream, c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      __proto__: 42,\n      [x]: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        // __proto__ is not allocated in the backing store.
        InObjectSlackTrackingTest::check_expected_properties(this as *mut InObjectSlackTrackingTest, 2, os);
        // Allocate for constant property.
        // Allocate for property with computed name.
        // Do not allocate for __proto__.
        print_str(os as *mut ostream, c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      [x]: 42,\n      __proto__: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        InObjectSlackTrackingTest::check_expected_properties(this as *mut InObjectSlackTrackingTest, 2, os);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_OBJECT_LITERAL_PROPERTY_BACKING_STORE_SIZE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_object_literal_property_backing_store_size_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_OBJECT_LITERAL_PROPERTY_BACKING_STORE_SIZE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ObjectLiteralPropertyBackingStoreSize".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 854)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 854), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 854), UniquePtrInObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest>, UniquePtrInObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest>(TestFactoryImpl::<InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest>::new_in_object_slack_tracking_test_object_literal_property_backing_store_size_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_OBJECT_LITERAL_PROPERTY_BACKING_STORE_SIZE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_OBJECT_LITERAL_PROPERTY_BACKING_STORE_SIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTestVtable {
        destroy: InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestObjectLiteralPropertyBackingStoreSizeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSlowModeSubclassTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSlowModeSubclassTest {
    pub unsafe fn test_body(this: *mut Self) {
        if V8_FLAGS.stress_concurrent_allocation.to_bool() {
            return;
        }
        rt::scoped!(vector<i32, allocator<i32>>, hierarchy_desc = vector::<i32, allocator<i32>>::new());
        let no_overflow_count: i32 = 5;
        for _ in 0..no_overflow_count {
            vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 50);
        }
        // This class should go dictionary mode.
        vector::<i32, allocator<i32>>::push_back_move(&raw mut hierarchy_desc, 1000);
        InObjectSlackTrackingTest::create_class_hierarchy(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
        );
        // For the last class in the hierarchy we need different checks.
        {
            let cur_class = no_overflow_count;
            rt::object!(string, class_name = get_class_name(cur_class));
            // Create |class_name| objects and check slack tracking.
            let new_script =
                InObjectSlackTrackingTest::get_new_object_script(this as *mut InObjectSlackTrackingTest, class_name);
            let func =
                InObjectSlackTrackingTest::get_lexical_string(this as *mut InObjectSlackTrackingTest, class_name);
            let obj = DirectHandle::<JSObject>::from_handle(InObjectSlackTrackingTest::run_i(
                this as *mut InObjectSlackTrackingTest,
                new_script,
            ));
            check!(JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"func->has_initial_map()");
            let initial_map = DirectHandle::<Map>::with_object(
                JSFunction::initial_map(func.arrow().arrow().arrow()),
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            );
            // Object should go dictionary mode.
            let _cmp = cmp_eq_impl_i32(
                JSObject::HEADER_SIZE,
                Map::instance_size(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"JSObject::kHeaderSize == obj->map()->instance_size()");
            check!(
                Map::is_dictionary_map(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
                c"obj->map()->is_dictionary_map()"
            );
            // One instance was created.
            check_eq!(
                Map::SLACK_TRACKING_COUNTER_START - 1,
                Map::construction_counter(initial_map.arrow().arrow().arrow()),
                c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
            );
            check!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for _ in 1..Map::GENEROUS_ALLOCATION_COUNT {
                check!(
                    Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = DirectHandle::<JSObject>::from_handle(InObjectSlackTrackingTest::run_i(
                    this as *mut InObjectSlackTrackingTest,
                    new_script,
                ));
                check!(
                    !InObjectSlackTrackingTest::is_object_shrinkable(
                        this as *mut InObjectSlackTrackingTest,
                        tmp.deref()
                    ),
                    c"!IsObjectShrinkable(*tmp)"
                );
            }
            check!(
                !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            check!(
                !InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
                c"!IsObjectShrinkable(*obj)"
            );
            // Object should stay in dictionary mode.
            let _cmp = cmp_eq_impl_i32(
                JSObject::HEADER_SIZE,
                Map::instance_size(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            );
            rt::check!(_cmp, v8_fatal, c"JSObject::kHeaderSize == obj->map()->instance_size()");
            check!(
                Map::is_dictionary_map(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
                c"obj->map()->is_dictionary_map()"
            );
        }
        // The other classes in the hierarchy are not affected.
        InObjectSlackTrackingTest::test_class_hierarchy(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
            no_overflow_count,
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SLOW_MODE_SUBCLASS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_slow_mode_subclass_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SLOW_MODE_SUBCLASS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SlowModeSubclass".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 972)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 972), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 972), UniquePtrInObjectSlackTrackingTestSlowModeSubclassTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSlowModeSubclassTest>, UniquePtrInObjectSlackTrackingTestSlowModeSubclassTest>(TestFactoryImpl::<InObjectSlackTrackingTestSlowModeSubclassTest>::new_in_object_slack_tracking_test_slow_mode_subclass_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSlowModeSubclassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SLOW_MODE_SUBCLASS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSlowModeSubclassTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSlowModeSubclassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SLOW_MODE_SUBCLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSlowModeSubclassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSlowModeSubclassTestVtable {
        destroy: InObjectSlackTrackingTestSlowModeSubclassTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSlowModeSubclassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSlowModeSubclassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassObjectBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassObjectBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_object_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_object_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassObjectBuiltin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1027)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1027), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1027), UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassObjectBuiltinTest>, UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassObjectBuiltinTest>::new_in_object_slack_tracking_test_subclass_object_builtin_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassObjectBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassObjectBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassObjectBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassObjectBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassObjectBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassObjectBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassObjectBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_object_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_object_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassObjectBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1031,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1031,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1031,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest>,
                        UniquePtrInObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest,
                    >(TestFactoryImpl::<
                        InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest,
                    >::new_in_object_slack_tracking_test_subclass_object_builtin_no_inline_new_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_OBJECT_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassObjectBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassFunctionBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassFunctionBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_function_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_function_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassFunctionBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1037,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1037,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1037,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InObjectSlackTrackingTestSubclassFunctionBuiltinTest>,
                    UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinTest,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTestSubclassFunctionBuiltinTest,
                >::new_in_object_slack_tracking_test_subclass_function_builtin_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassFunctionBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassFunctionBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassFunctionBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassFunctionBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassFunctionBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassFunctionBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassFunctionBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_function_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_function_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassFunctionBuiltinNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1041)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1041), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1041), UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_function_builtin_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_FUNCTION_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassFunctionBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBooleanBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassBooleanBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_boolean_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_boolean_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassBooleanBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1047,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1047,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1047,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InObjectSlackTrackingTestSubclassBooleanBuiltinTest>,
                    UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinTest,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTestSubclassBooleanBuiltinTest,
                >::new_in_object_slack_tracking_test_subclass_boolean_builtin_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassBooleanBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBooleanBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBooleanBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBooleanBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassBooleanBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassBooleanBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassBooleanBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_boolean_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_boolean_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassBooleanBuiltinNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1051)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1051), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1051), UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_boolean_builtin_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_BOOLEAN_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassBooleanBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassErrorBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassErrorBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_error_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_error_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassErrorBuiltin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1057)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1057), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1057), UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassErrorBuiltinTest>, UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassErrorBuiltinTest>::new_in_object_slack_tracking_test_subclass_error_builtin_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassErrorBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassErrorBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassErrorBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassErrorBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassErrorBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassErrorBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassErrorBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_error_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_error_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassErrorBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1061,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1061,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1061,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest>,
                        UniquePtrInObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest,
                    >(TestFactoryImpl::<
                        InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest,
                    >::new_in_object_slack_tracking_test_subclass_error_builtin_no_inline_new_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ERROR_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassErrorBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassNumberBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassNumberBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_number_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_number_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassNumberBuiltin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1067)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1067), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1067), UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassNumberBuiltinTest>, UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassNumberBuiltinTest>::new_in_object_slack_tracking_test_subclass_number_builtin_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassNumberBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassNumberBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassNumberBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassNumberBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassNumberBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassNumberBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassNumberBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_number_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_number_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassNumberBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1071,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1071,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1071,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest>,
                        UniquePtrInObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest,
                    >(TestFactoryImpl::<
                        InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest,
                    >::new_in_object_slack_tracking_test_subclass_number_builtin_no_inline_new_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_NUMBER_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassNumberBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassDateBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassDateBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_date_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_date_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassDateBuiltin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1077)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1077), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1077), UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassDateBuiltinTest>, UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassDateBuiltinTest>::new_in_object_slack_tracking_test_subclass_date_builtin_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassDateBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassDateBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassDateBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassDateBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassDateBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassDateBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassDateBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_date_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_date_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassDateBuiltinNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1081)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1081), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1081), UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_date_builtin_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_DATE_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassDateBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassStringBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassStringBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_string_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_string_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassStringBuiltin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1087)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1087), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1087), UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassStringBuiltinTest>, UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassStringBuiltinTest>::new_in_object_slack_tracking_test_subclass_string_builtin_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassStringBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassStringBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassStringBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassStringBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassStringBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassStringBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassStringBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_string_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_string_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassStringBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1091,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1091,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1091,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest>,
                        UniquePtrInObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest,
                    >(TestFactoryImpl::<
                        InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest,
                    >::new_in_object_slack_tracking_test_subclass_string_builtin_no_inline_new_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_STRING_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassStringBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassRegExpBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassRegExpBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_regexp_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_regexp_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassRegExpBuiltin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1097)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1097), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1097), UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassRegExpBuiltinTest>, UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassRegExpBuiltinTest>::new_in_object_slack_tracking_test_subclass_regexp_builtin_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassRegExpBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassRegExpBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassRegExpBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassRegExpBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassRegExpBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassRegExpBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassRegExpBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_regexp_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_regexp_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassRegExpBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1101,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1101,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1101,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest>,
                        UniquePtrInObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest,
                    >(TestFactoryImpl::<
                        InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest,
                    >::new_in_object_slack_tracking_test_subclass_regexp_builtin_no_inline_new_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_REGEXP_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassRegExpBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassArrayBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_array_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_array_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassArrayBuiltin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1107)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1107), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1107), UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassArrayBuiltinTest>, UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassArrayBuiltinTest>::new_in_object_slack_tracking_test_subclass_array_builtin_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassArrayBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest),
    pub setup: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassArrayBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassArrayBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassArrayBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassArrayBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassArrayBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_array_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_array_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassArrayBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1111,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1111,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1111,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest>,
                        UniquePtrInObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest,
                    >(TestFactoryImpl::<
                        InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest,
                    >::new_in_object_slack_tracking_test_subclass_array_builtin_no_inline_new_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassArrayBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_typed_array_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_typed_array_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassTypedArrayBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1117,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1117,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1117,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest>,
                    UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinTest,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest,
                >::new_in_object_slack_tracking_test_subclass_typed_array_builtin_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTypedArrayBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassTypedArrayBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassTypedArrayBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassTypedArrayBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_typed_array_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_typed_array_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassTypedArrayBuiltinNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1121)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1121), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1121), UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_typed_array_builtin_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TYPED_ARRAY_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassTypedArrayBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassCollectionBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassCollectionBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_collection_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_collection_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassCollectionBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1127,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1127,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1127,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InObjectSlackTrackingTestSubclassCollectionBuiltinTest>,
                    UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinTest,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTestSubclassCollectionBuiltinTest,
                >::new_in_object_slack_tracking_test_subclass_collection_builtin_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassCollectionBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassCollectionBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassCollectionBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassCollectionBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassCollectionBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassCollectionBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassCollectionBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_collection_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_collection_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassCollectionBuiltinNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1131)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1131), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1131), UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_collection_builtin_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_COLLECTION_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassCollectionBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_array_buffer_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_array_buffer_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassArrayBufferBuiltin".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1137)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1137), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1137), UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest>, UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest>::new_in_object_slack_tracking_test_subclass_array_buffer_builtin_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBufferBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassArrayBufferBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassArrayBufferBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassArrayBufferBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_array_buffer_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_array_buffer_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassArrayBufferBuiltinNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1141)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1141), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1141), UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_array_buffer_builtin_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_ARRAY_BUFFER_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassArrayBufferBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassPromiseBuiltinTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassPromiseBuiltinTest {
    pub unsafe fn test_body(this: *mut Self) {
        InObjectSlackTrackingTest::test_subclass_promise_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_promise_builtin_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassPromiseBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1147,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1147,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1147,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InObjectSlackTrackingTestSubclassPromiseBuiltinTest>,
                    UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinTest,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTestSubclassPromiseBuiltinTest,
                >::new_in_object_slack_tracking_test_subclass_promise_builtin_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassPromiseBuiltinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassPromiseBuiltinTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassPromiseBuiltinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassPromiseBuiltinTestVtable {
        destroy: InObjectSlackTrackingTestSubclassPromiseBuiltinTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassPromiseBuiltinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassPromiseBuiltinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_inline_new = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).inline_new, false));
        Heap::disable_inline_allocation(Isolate::heap_mut(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        InObjectSlackTrackingTest::test_subclass_promise_builtin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_promise_builtin_no_inline_new_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_NO_INLINE_NEW_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubclassPromiseBuiltinNoInlineNew".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1151)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1151), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1151), UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest>, UniquePtrInObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest>(TestFactoryImpl::<InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest>::new_in_object_slack_tracking_test_subclass_promise_builtin_no_inline_new_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_NO_INLINE_NEW_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_PROMISE_BUILTIN_NO_INLINE_NEW_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTestVtable {
        destroy: InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassPromiseBuiltinNoInlineNewTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest {
    pub unsafe fn test_body(this: *mut Self) {
        TestWithNativeContext::run_js(this as *mut TestWithNativeContext, c"Object.setPrototypeOf(B, A);\nfunction A() {\n  this.a0 = 0;\n  this.a1 = 1;\n  this.a2 = 1;\n  this.a3 = 1;\n  this.a4 = 1;\n  this.a5 = 1;\n  this.a6 = 1;\n  this.a7 = 1;\n  this.a8 = 1;\n  this.a9 = 1;\n  this.a10 = 1;\n  this.a11 = 1;\n  this.a12 = 1;\n  this.a13 = 1;\n  this.a14 = 1;\n  this.a15 = 1;\n  this.a16 = 1;\n  this.a17 = 1;\n  this.a18 = 1;\n  this.a19 = 1;\n};\nfunction B() {\n  A.call(this);\n  this.b = 1;\n};\n".as_ptr());
        let func = TestWithIsolate::get_global(this as *mut TestWithIsolate, c"B".as_ptr());
        // Zero instances have been created so far.
        check!(!JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"!func->has_initial_map()");
        let new_script =
            InObjectSlackTrackingTest::v8_compile(this as *mut InObjectSlackTrackingTest, c"new B()".as_ptr());
        InObjectSlackTrackingTest::run_i(this as *mut InObjectSlackTrackingTest, new_script);
        check!(JSFunction::has_initial_map(func.arrow().arrow().arrow()), c"func->has_initial_map()");
        let initial_map = DirectHandle::<Map>::with_object(
            JSFunction::initial_map(func.arrow().arrow().arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp =
            cmp_eq_impl_7(instance_types::JS_OBJECT_TYPE, Map::instance_type(initial_map.arrow().arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == initial_map->instance_type()");
        // One instance of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 1,
            Map::construction_counter(initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create two instances in order to ensure that |obj|.o is a data field
        // in case of Function subclassing.
        let obj = DirectHandle::<JSObject>::from_handle(InObjectSlackTrackingTest::run_i(
            this as *mut InObjectSlackTrackingTest,
            new_script,
        ));
        // Two instances of a subclass created.
        check_eq!(
            Map::SLACK_TRACKING_COUNTER_START - 2,
            Map::construction_counter(initial_map.arrow().arrow().arrow()),
            c"Map::kSlackTrackingCounterStart - 2 == initial_map->construction_counter()"
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(
            InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
            c"IsObjectShrinkable(*obj)"
        );
        // Create several subclass instances to complete the tracking.
        for _ in 2..Map::GENEROUS_ALLOCATION_COUNT {
            check!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::from_handle(InObjectSlackTrackingTest::run_i(
                this as *mut InObjectSlackTrackingTest,
                new_script,
            ));
            check_eq_4!(
                Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
                InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, tmp.deref()),
                c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        check!(
            !Map::is_inobject_slack_tracking_in_progress(initial_map.arrow().arrow().arrow()),
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        check!(
            !InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
            c"!IsObjectShrinkable(*obj)"
        );
        // No slack left.
        check_eq!(
            21,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"21 == obj->map()->GetInObjectProperties()"
        );
        let _cmp = cmp_eq_impl_7(
            instance_types::JS_OBJECT_TYPE,
            Map::instance_type(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"JS_OBJECT_TYPE == obj->map()->instance_type()");
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TRANSPILED_CLASS_HIERARCHY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_subclass_transpiled_class_hierarchy_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TRANSPILED_CLASS_HIERARCHY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SubclassTranspiledClassHierarchy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1157,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1157,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1157,
            ),
            UniquePtrInObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest>,
                        UniquePtrInObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest,
                    >(TestFactoryImpl::<
                        InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest,
                    >::new_in_object_slack_tracking_test_subclass_transpiled_class_hierarchy_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TRANSPILED_CLASS_HIERARCHY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_SUBCLASS_TRANSPILED_CLASS_HIERARCHY_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTestVtable {
        destroy: InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestSubclassTranspiledClassHierarchyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853ClassConstructorTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestRegress8853ClassConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // For classes without any this.prop assignments in their
        // constructors we start out with 10 inobject properties.
        let mut obj = InObjectSlackTrackingTest::compile_run_i(
            this as *mut InObjectSlackTrackingTest,
            c"new (class {});\n".as_ptr(),
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(
                HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()
            ),
            c"obj->map()->IsInobjectSlackTrackingInProgress()"
        );
        check!(
            InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
            c"IsObjectShrinkable(*obj)"
        );
        check_eq!(
            10,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"10 == obj->map()->GetInObjectProperties()"
        );
        // For classes with N explicit this.prop assignments in their
        // constructors we start out with N+8 inobject properties.
        obj = InObjectSlackTrackingTest::compile_run_i(
            this as *mut InObjectSlackTrackingTest,
            c"new (class {\n  constructor() {\n    this.x = 1;\n    this.y = 2;\n    this.z = 3;\n  }\n});\n".as_ptr(),
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(
                HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()
            ),
            c"obj->map()->IsInobjectSlackTrackingInProgress()"
        );
        check!(
            InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
            c"IsObjectShrinkable(*obj)"
        );
        check_eq!(
            3 + 8,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"3 + 8 == obj->map()->GetInObjectProperties()"
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_regress8853_class_constructor_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Regress8853_ClassConstructor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1231)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1231), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1231), UniquePtrInObjectSlackTrackingTestRegress8853ClassConstructorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestRegress8853ClassConstructorTest>, UniquePtrInObjectSlackTrackingTestRegress8853ClassConstructorTest>(TestFactoryImpl::<InObjectSlackTrackingTestRegress8853ClassConstructorTest>::new_in_object_slack_tracking_test_regress8853_class_constructor_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestRegress8853ClassConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_CONSTRUCTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853ClassConstructorTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestRegress8853ClassConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestRegress8853ClassConstructorTestVtable {
        destroy: InObjectSlackTrackingTestRegress8853ClassConstructorTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestRegress8853ClassConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestRegress8853ClassConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853ClassHierarchyTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestRegress8853ClassHierarchyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // For class hierarchies without any this.prop assignments in their
        // constructors we reserve 2 inobject properties per constructor plus
        // 8 inobject properties slack on top.
        rt::scoped!(string, base = string::with_s(c"(class {})".as_ptr(), rt::zeroed!(allocator<i8>)));
        for i in 1..10i32 {
            let mut script = rt::room!(string);
            {
                rt::temp!(t, string);
                add_str_copy(t.p(), c"new ".as_ptr(), &raw const base);
                add_str_string(&raw mut script, t.live(), c";\n".as_ptr());
            }
            let _script = rt::guard(&raw mut script);
            let obj = InObjectSlackTrackingTest::compile_run_i(
                this as *mut InObjectSlackTrackingTest,
                string::c_str(&raw const script),
            );
            check!(
                Map::is_inobject_slack_tracking_in_progress(
                    HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()
                ),
                c"obj->map()->IsInobjectSlackTrackingInProgress()"
            );
            check!(
                InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
                c"IsObjectShrinkable(*obj)"
            );
            check_eq!(
                8 + 2 * i,
                Map::get_in_object_properties(
                    HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()
                ),
                c"8 + 2 * i == obj->map()->GetInObjectProperties()"
            );
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"(class extends ".as_ptr(), &raw const base);
                        t.live()
                    },
                    c" {})".as_ptr(),
                );
                string::assign_move(&raw mut base, t_2.live());
            }
        }
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_HIERARCHY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_regress8853_class_hierarchy_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_HIERARCHY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Regress8853_ClassHierarchy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1254,
            ))
            .0,
            get_type_id_in_object_slack_tracking_test(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1254,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1254,
            ),
            UniquePtrInObjectSlackTrackingTestRegress8853ClassHierarchyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<InObjectSlackTrackingTestRegress8853ClassHierarchyTest>,
                    UniquePtrInObjectSlackTrackingTestRegress8853ClassHierarchyTest,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTestRegress8853ClassHierarchyTest,
                >::new_in_object_slack_tracking_test_regress8853_class_hierarchy_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTestRegress8853ClassHierarchyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_HIERARCHY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853ClassHierarchyTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest),
    pub setup:
        unsafe fn(*mut InObjectSlackTrackingTestRegress8853ClassHierarchyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_CLASS_HIERARCHY_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestRegress8853ClassHierarchyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestRegress8853ClassHierarchyTestVtable {
        destroy: InObjectSlackTrackingTestRegress8853ClassHierarchyTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestRegress8853ClassHierarchyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestRegress8853ClassHierarchyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853FunctionConstructorTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestRegress8853FunctionConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // For constructor functions without any this.prop assignments in
        // them we start out with 10 inobject properties.
        let mut obj = InObjectSlackTrackingTest::compile_run_i(
            this as *mut InObjectSlackTrackingTest,
            c"new (function() {});\n".as_ptr(),
        );
        check!(
            Map::is_inobject_slack_tracking_in_progress(
                HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()
            ),
            c"obj->map()->IsInobjectSlackTrackingInProgress()"
        );
        check!(
            InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
            c"IsObjectShrinkable(*obj)"
        );
        check_eq!(
            10,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"10 == obj->map()->GetInObjectProperties()"
        );
        // For constructor functions with N explicit this.prop assignments
        // in them we start out with N+8 inobject properties.
        obj = InObjectSlackTrackingTest::compile_run_i(this as *mut InObjectSlackTrackingTest, c"new (function() {\n  this.a = 1;\n  this.b = 2;\n  this.c = 3;\n  this.d = 3;\n  this.c = 3;\n  this.f = 3;\n});\n".as_ptr());
        check!(
            Map::is_inobject_slack_tracking_in_progress(
                HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()
            ),
            c"obj->map()->IsInobjectSlackTrackingInProgress()"
        );
        check!(
            InObjectSlackTrackingTest::is_object_shrinkable(this as *mut InObjectSlackTrackingTest, obj.deref()),
            c"IsObjectShrinkable(*obj)"
        );
        check_eq!(
            6 + 8,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"6 + 8 == obj->map()->GetInObjectProperties()"
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_FUNCTION_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_regress8853_function_constructor_test_test_info() {
    *IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_FUNCTION_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Regress8853_FunctionConstructor".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1269)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1269), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1269), UniquePtrInObjectSlackTrackingTestRegress8853FunctionConstructorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestRegress8853FunctionConstructorTest>, UniquePtrInObjectSlackTrackingTestRegress8853FunctionConstructorTest>(TestFactoryImpl::<InObjectSlackTrackingTestRegress8853FunctionConstructorTest>::new_in_object_slack_tracking_test_regress8853_function_constructor_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestRegress8853FunctionConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            rt::table!(IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_FUNCTION_CONSTRUCTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestRegress8853FunctionConstructorTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestRegress8853FunctionConstructorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_REGRESS8853_FUNCTION_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTestRegress8853FunctionConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTestRegress8853FunctionConstructorTestVtable {
        destroy: InObjectSlackTrackingTestRegress8853FunctionConstructorTest::destroy,
        delete: |p0| unsafe {
            InObjectSlackTrackingTestRegress8853FunctionConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InObjectSlackTrackingTestRegress8853FunctionConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = InObjectSlackTrackingTest::compile_run_i(this as *mut InObjectSlackTrackingTest, c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n});\n".as_ptr());
        check_eq!(
            11 + 8,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"11 + 8 == obj->map()->GetInObjectProperties()"
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_LAZY_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_instance_fields_are_properties_default_constructor_lazy_test_test_info()
 {
    *IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_LAZY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InstanceFieldsArePropertiesDefaultConstructorLazy".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1294)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1294), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1294), UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest>, UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest>(TestFactoryImpl::<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest>::new_in_object_slack_tracking_test_instance_fields_are_properties_default_constructor_lazy_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_LAZY_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_LAZY_TEST_VTABLE:
    rt::Const<(rt::VTable<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTestVtable {
            destroy: InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest::destroy,
            delete: |p0| unsafe {
                InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorLazyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let obj = InObjectSlackTrackingTest::compile_run_i(this as *mut InObjectSlackTrackingTest, c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n  constructor() {\n    this.x11 = null;\n    this.x12 = null;\n    this.x12 = null;\n    this.x14 = null;\n    this.x15 = null;\n    this.x16 = null;\n    this.x17 = null;\n    this.x18 = null;\n    this.x19 = null;\n    this.x20 = null;\n  }\n});\n".as_ptr());
        check_eq!(
            21 + 8,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"21 + 8 == obj->map()->GetInObjectProperties()"
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_LAZY_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_instance_fields_are_properties_fields_and_constructor_lazy_test_test_info()
 {
    *IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_LAZY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InstanceFieldsArePropertiesFieldsAndConstructorLazy".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1313)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1313), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1313), UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest>, UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest>(TestFactoryImpl::<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest>::new_in_object_slack_tracking_test_instance_fields_are_properties_fields_and_constructor_lazy_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_LAZY_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_LAZY_TEST_VTABLE:
    rt::Const<(rt::VTable<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTestVtable {
            destroy: InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest::destroy,
            delete: |p0| unsafe {
                InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorLazyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_lazy = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).lazy, false));
        let obj = InObjectSlackTrackingTest::compile_run_i(this as *mut InObjectSlackTrackingTest, c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n});\n".as_ptr());
        check_eq!(
            11 + 8,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"11 + 8 == obj->map()->GetInObjectProperties()"
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_EAGER_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_instance_fields_are_properties_default_constructor_eager_test_test_info()
 {
    *IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_EAGER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InstanceFieldsArePropertiesDefaultConstructorEager".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1344)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1344), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1344), UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest>, UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest>(TestFactoryImpl::<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest>::new_in_object_slack_tracking_test_instance_fields_are_properties_default_constructor_eager_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_EAGER_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_DEFAULT_CONSTRUCTOR_EAGER_TEST_VTABLE:
    rt::Const<(rt::VTable<InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTestVtable {
            destroy: InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest::destroy,
            delete: |p0| unsafe {
                InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: InObjectSlackTrackingTestInstanceFieldsArePropertiesDefaultConstructorEagerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest {
    pub base: InObjectSlackTrackingTest,
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(no_lazy = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).lazy, false));
        let obj = InObjectSlackTrackingTest::compile_run_i(this as *mut InObjectSlackTrackingTest, c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n  constructor() {\n    this.x11 = null;\n    this.x12 = null;\n    this.x12 = null;\n    this.x14 = null;\n    this.x15 = null;\n    this.x16 = null;\n    this.x17 = null;\n    this.x18 = null;\n    this.x19 = null;\n    this.x20 = null;\n  }\n});\n".as_ptr());
        check_eq!(
            21 + 8,
            Map::get_in_object_properties(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"21 + 8 == obj->map()->GetInObjectProperties()"
        );
    }
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_EAGER_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_in_object_slack_tracking_test_instance_fields_are_properties_fields_and_constructor_eager_test_test_info()
 {
    *IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_EAGER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InstanceFieldsArePropertiesFieldsAndConstructorEager".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1365)).0, get_type_id_in_object_slack_tracking_test(), SuiteApiResolver::<InObjectSlackTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1365), SuiteApiResolver::<InObjectSlackTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(), 1365), UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest>, UniquePtrInObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest>(TestFactoryImpl::<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest>::new_in_object_slack_tracking_test_instance_fields_are_properties_fields_and_constructor_eager_test())).0) as *mut TestFactoryBase)
    };
}

impl InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InObjectSlackTrackingTest::construct(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) = rt::table!(
            IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_EAGER_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InObjectSlackTrackingTest::destroy(this as *mut InObjectSlackTrackingTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTestVtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub set_up: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub tear_down: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub test_body: unsafe fn(*mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest),
    pub setup: unsafe fn(
        *mut InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static IN_OBJECT_SLACK_TRACKING_TEST_INSTANCE_FIELDS_ARE_PROPERTIES_FIELDS_AND_CONSTRUCTOR_EAGER_TEST_VTABLE:
    rt::Const<(rt::VTable<InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTestVtable {
            destroy: InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest::destroy,
            delete: |p0| unsafe {
                InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: InObjectSlackTrackingTestInstanceFieldsArePropertiesFieldsAndConstructorEagerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
