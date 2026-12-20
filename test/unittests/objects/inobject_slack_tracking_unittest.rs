// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/inobject-slack-tracking-unittest.cc

use crate::instance_types;
use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1444_41444, __Cr_unique_ptr_6f3a_66f3a, __Cr_unique_ptr_85c9_885c9, __Cr_unique_ptr_9e9d_49e9d,
    __Cr_unique_ptr_c0aa_2c0aa, __Cr_unique_ptr_cabf_ecabf, __Cr_unique_ptr_ec37_fec37, __Cr_unique_ptr_f278_7f278,
    make_unique_T_712, unique_ptr_0449, unique_ptr_08bd, unique_ptr_0d92, unique_ptr_11a9, unique_ptr_12d7,
    unique_ptr_190d, unique_ptr_1f51, unique_ptr_2bff, unique_ptr_33ee, unique_ptr_3c70, unique_ptr_4163,
    unique_ptr_4475, unique_ptr_4aad, unique_ptr_4ac6, unique_ptr_4f37, unique_ptr_57e2, unique_ptr_5a4a,
    unique_ptr_5b70, unique_ptr_6416, unique_ptr_674b, unique_ptr_6d39, unique_ptr_6f1c, unique_ptr_744a,
    unique_ptr_818e, unique_ptr_8400, unique_ptr_99d7, unique_ptr_a027, unique_ptr_a9d9, unique_ptr_ab1c,
    unique_ptr_ad2d, unique_ptr_ae31, unique_ptr_b1e7, unique_ptr_b39c, unique_ptr_b4fe, unique_ptr_bcd8,
    unique_ptr_c1ae, unique_ptr_c1e9, unique_ptr_c6e4, unique_ptr_cb2e, unique_ptr_d531, unique_ptr_dc98,
    unique_ptr_e507, unique_ptr_f358,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string,
};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_eb435,
    base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::{Context, ScriptContextTable};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsHeapNumber};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::Representation;
use crate::src::objects::scope_info::VariableLookupResult;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_InObjectSlackTrackingTest;
use crate::test_::unittests::test_utils::{
    TestWithNativeContext, WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const kMaxInobjectProperties: i32 = JSObject::kMaxInObjectProperties;

pub unsafe fn OpenHandle_JSObject(value: Local<Value>) -> Handle<JSObject> {
    let obj = Utils::OpenHandle_Data_ptr(Local::<Value>::op_deref(&raw const value) as *const Data, false);
    internal_Cast_T_SourceLocation_520_d4b93::<Object, JSObject>(obj, SourceLocation::CurrentIfDebug())
}

pub unsafe fn GetFieldValue(
    obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    property_index: i32,
) -> Tagged_Object {
    let index = FieldIndex::ForPropertyIndex(
        HeapObject::map(obj.op_arrow() as *const HeapObject),
        property_index,
        Representation::Tagged(),
    );
    JSObject::RawFastPropertyAt(obj.op_arrow(), index).base
}

pub unsafe fn GetDoubleFieldValue_FieldIndex(
    obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    field_index: FieldIndex,
) -> f64 {
    let value = JSObject::RawFastPropertyAt(obj.op_arrow(), field_index).base;
    if IsHeapNumber(value) {
        HeapNumber::value(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(value, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
    } else {
        Object::NumberValue_Tagged_Object(value)
    }
}

pub unsafe fn GetDoubleFieldValue(obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>, property_index: i32) -> f64 {
    let index = FieldIndex::ForPropertyIndex(
        HeapObject::map(obj.op_arrow() as *const HeapObject),
        property_index,
        Representation::Tagged(),
    );
    GetDoubleFieldValue_FieldIndex(obj, index)
}

pub unsafe fn GetClassName(ret: *mut string, class_index: i32) {
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"A".as_ptr()), class_index);
    ostringstream::str__const(ret, os);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest),
    pub Setup: unsafe fn(*mut InObjectSlackTrackingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_VTABLE: rt::Const<(rt::VTable<InObjectSlackTrackingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InObjectSlackTrackingTest_vtable {
            destroy: InObjectSlackTrackingTest::dtor,
            delete: |p0| unsafe {
                InObjectSlackTrackingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl InObjectSlackTrackingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const InObjectSlackTrackingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn v8_compile(this: *mut Self, source: *const i8) -> Local<Script> {
        MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                source,
            ),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, script: Local<Script>) -> Local<Value> {
        let mut result = Local::<Value>::new();
        if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            &raw mut result,
        ) {
            return result;
        }
        Local::<Value>::new()
    }

    #[inline]
    pub unsafe fn GetLexical_JSFunction(this: *mut Self, name: *const i8) -> DirectHandle<JSFunction> {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let str_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
        ));
        let script_contexts = DirectHandle::<ScriptContextTable>::internal_new_T_Isolate_ptr_439a9(
            Context::script_context_table(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
            ),
            isolate,
        );
        let mut lookup_result = rt::room!(VariableLookupResult);
        if ScriptContextTable::Lookup(
            script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            str_name,
            &raw mut lookup_result,
        ) {
            let script_context =
                DirectHandle::<Context>::internal_new_T_674_f08ef(internal_handle_T_Isolate_ptr_72_3c72b::<Context>(
                    ScriptContextTable::get(
                        script_contexts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        lookup_result.context_index,
                    ),
                    isolate,
                ));
            let result = Context::Get(script_context, lookup_result.slot_index, isolate);
            return internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
                result,
                SourceLocation::CurrentIfDebug(),
            );
        }
        DirectHandle::<JSFunction>::new()
    }

    #[inline]
    pub unsafe fn GetLexical_JSFunction_string_ref(this: *mut Self, name: *const string) -> DirectHandle<JSFunction> {
        Self::GetLexical_JSFunction(this, string::__Cr_c_str_const_e0295(name))
    }

    #[inline]
    pub unsafe fn RunI_JSObject(this: *mut Self, script: Local<Script>) -> Handle<JSObject> {
        OpenHandle_JSObject(Self::Run(this, script))
    }

    #[inline]
    pub unsafe fn CompileRunI_JSObject(this: *mut Self, script: *const i8) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(TestWithNativeContext::RunJS::<
            JSObject,
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *mut TestWithNativeContext, script))
    }

    #[inline]
    pub unsafe fn IsObjectShrinkable(this: *mut Self, obj: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>) -> bool {
        let filler_map = DirectHandle::<Map>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_one_pointer_filler_map_54636(Isolate::factory(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )) as *mut FactoryBase<Factory>),
        );
        let inobject_properties =
            Map::GetInObjectProperties(HeapObject::map(obj.op_arrow() as *const HeapObject).op_arrow());
        let unused = Map::UnusedPropertyFields(HeapObject::map(obj.op_arrow() as *const HeapObject).op_arrow());
        if unused == 0 {
            return false;
        }
        let packed_filler = MapWord::FromMap(filler_map.internal_op_deref_const_6bcd5()).ptr();
        for i in inobject_properties.wrapping_sub(unused)..inobject_properties {
            if packed_filler != GetFieldValue(obj, i).base.ptr() {
                return false;
            }
        }
        true
    }

    /// Creates class hierarchy of length matching the |hierarchy_desc| length and
    /// with the number of fields at i'th level equal to |hierarchy_desc[i]|.
    #[inline]
    pub unsafe fn CreateClassHierarchy(this: *mut Self, hierarchy_desc: *const vector_i32) {
        rt::local!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"'use strict';\n\n".as_ptr());
        let n = vector_i32::size(hierarchy_desc) as i32;
        for cur_class in 0..n {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"class A".as_ptr()), cur_class);
            if cur_class > 0 {
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c" extends A".as_ptr()),
                    cur_class.wrapping_sub(1),
                );
            }
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c" {\n  constructor(...args) {\n".as_ptr());
            if cur_class > 0 {
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"    super(...args);\n".as_ptr());
            }
            let fields_count = *vector_i32::op_index_const(hierarchy_desc, cur_class as usize);
            for k in 0..fields_count {
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"    this.f".as_ptr()),
                                        cur_class,
                                    ),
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
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"  }\n};\n\n".as_ptr());
        }
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), os);
            TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                this as *mut TestWithNativeContext,
                string::__Cr_c_str_const_e0295(t_1.live()),
            );
        }
    }

    #[inline]
    pub unsafe fn GetNewObjectScript(this: *mut Self, class_name: *const string) -> Local<Script> {
        rt::local!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"new ".as_ptr()),
                class_name,
            ),
            c"();".as_ptr(),
        );
        {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), os);
            Self::v8_compile(this, string::__Cr_c_str_const_e0295(t_1.live()))
        }
    }

    /// Test that in-object slack tracking works as expected for first |n| classes
    /// in the hierarchy.
    /// This test works only for if the total property count is less than maximum
    /// in-object properties count.
    #[inline]
    pub unsafe fn TestClassHierarchy(this: *mut Self, hierarchy_desc: *const vector_i32, n: i32) {
        let mut fields_count: i32 = 0;
        for cur_class in 0..n {
            rt::local!(class_name, string);
            GetClassName(class_name, cur_class);
            let _class_name = rt::guard(class_name);
            let fields_count_at_current_level = *vector_i32::op_index_const(hierarchy_desc, cur_class as usize);
            fields_count = fields_count.wrapping_add(fields_count_at_current_level);
            // This test is not suitable for in-object properties count overflow case.
            let _cmp = CmpLTImpl_i32_i32(fields_count, kMaxInobjectProperties);
            rt::check!(_cmp, V8_Fatal, c"fields_count < kMaxInobjectProperties");
            // Create |class_name| objects and check slack tracking.
            let new_script = Self::GetNewObjectScript(this, class_name);
            let func = Self::GetLexical_JSFunction_string_ref(this, class_name);
            let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_script));
            rt::check!(
                JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"func->has_initial_map()"
            );
            let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                JSFunction::initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            // There must be at least some slack.
            let _cmp = CmpLTImpl_i32_i32(
                fields_count,
                Map::GetInObjectProperties(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"fields_count < obj->map()->GetInObjectProperties()");
            // One instance was created.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                Map::kSlackTrackingCounterStart - 1,
                Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()");
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for i in 1..Map::kGenerousAllocationCount {
                rt::check!(
                    Map::IsInobjectSlackTrackingInProgress(
                        initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    ),
                    V8_Fatal,
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_script));
                let _cmp = CmpEQImpl_bool_bool(
                    Map::IsInobjectSlackTrackingInProgress(
                        initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    Self::IsObjectShrinkable(this, tmp.internal_op_deref_const_6bcd5()),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
                );
                if !Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) {
                    // Turbofan can force completion of in-object slack tracking.
                    break;
                }
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    Map::kSlackTrackingCounterStart.wrapping_sub(i).wrapping_sub(1),
                    Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                );
                rt::check!(
                    _cmp,
                    V8_Fatal,
                    c"Map::kSlackTrackingCounterStart - i - 1 == initial_map->construction_counter()"
                );
            }
            rt::check!(
                !Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            rt::check!(
                !Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"!IsObjectShrinkable(*obj)"
            );
            // No slack left.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                fields_count,
                Map::GetInObjectProperties(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"fields_count == obj->map()->GetInObjectProperties()");
        }
    }

    #[inline]
    pub unsafe fn TestSubclassChain(this: *mut Self, hierarchy_desc: *const vector_i32) {
        Self::CreateClassHierarchy(this, hierarchy_desc);
        Self::TestClassHierarchy(this, hierarchy_desc, vector_i32::size(hierarchy_desc) as i32);
    }

    #[inline]
    pub unsafe fn CheckExpectedProperties(this: *mut Self, expected: i32, os: *mut ostringstream) {
        let obj: DirectHandle<HeapObject> = {
            rt::temp!(t_1, string);
            ostringstream::str__const(t_1.p(), os);
            DirectHandle::<HeapObject>::internal_new_T_674_f08ef(TestWithNativeContext::RunJS::<
                HeapObject,
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *mut TestWithNativeContext,
                string::__Cr_c_str_const_e0295(t_1.live()),
            ))
        };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()).op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"expected == obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn TestSubclassBuiltin(
        this: *mut Self,
        subclass_name: *const i8,
        instance_type: InstanceType,
        builtin_name: *const i8,
        ctor_arguments: *const i8,
        builtin_properties_count: i32,
    ) {
        {
            rt::local!(os, ostringstream);
            ostringstream::ctor(os);
            let _os = rt::guard(os);
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"'use strict';\nclass ".as_ptr()), subclass_name), c" extends ".as_ptr()), builtin_name), c" {\n  constructor(...args) {\n    super(...args);\n    this.a = 42;\n    this.d = 4.2;\n    this.o = this;\n  }\n};\n".as_ptr());
            {
                rt::temp!(t_1, string);
                ostringstream::str__const(t_1.p(), os);
                TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                    this as *mut TestWithNativeContext,
                    string::__Cr_c_str_const_e0295(t_1.live()),
                );
            }
        }
        let func = Self::GetLexical_JSFunction(this, subclass_name);
        // Zero instances were created so far.
        rt::check!(
            !JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!func->has_initial_map()"
        );
        let new_script: Local<Script> = {
            rt::local!(os, ostringstream);
            ostringstream::ctor(os);
            let _os_2 = rt::guard(os);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"new ".as_ptr()),
                            subclass_name,
                        ),
                        c"(".as_ptr(),
                    ),
                    ctor_arguments,
                ),
                c");".as_ptr(),
            );
            {
                rt::temp!(t_2, string);
                ostringstream::str__const(t_2.p(), os);
                Self::v8_compile(this, string::__Cr_c_str_const_e0295(t_2.live()))
            }
        };
        Self::RunI_JSObject(this, new_script);
        rt::check!(
            JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"func->has_initial_map()"
        );
        let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            instance_type,
            Map::instance_type(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"instance_type == initial_map->instance_type()");
        // One instance of a subclass created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 1,
            Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create two instances in order to ensure that |obj|.o is a data field
        // in case of Function subclassing.
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_script));
        // Two instances of a subclass created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 2,
            Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 2 == initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        let _cmp = CmpLTImpl_i32_i32(
            builtin_properties_count.wrapping_add(5),
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"builtin_properties_count + 5 < obj->map()->GetInObjectProperties()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(42),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), builtin_properties_count),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, builtin_properties_count + 0)");
        let _cmp = CmpEQImpl_f64_f64(
            4.2,
            GetDoubleFieldValue(obj.internal_op_deref_const_6bcd5(), builtin_properties_count.wrapping_add(1)),
        );
        rt::check!(_cmp, V8_Fatal, c"4.2 == GetDoubleFieldValue(*obj, builtin_properties_count + 1)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<JSObject>(
            obj.internal_op_deref_const_6bcd5(),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), builtin_properties_count.wrapping_add(2)),
        );
        rt::check!(_cmp, V8_Fatal, c"*obj == GetFieldValue(*obj, builtin_properties_count + 2)");
        rt::check!(
            Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        // Create several subclass instances to complete the tracking.
        for _ in 2..Map::kGenerousAllocationCount {
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_script));
            let _cmp = CmpEQImpl_bool_bool(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                Self::IsObjectShrinkable(this, tmp.internal_op_deref_const_6bcd5()),
            );
            rt::check!(_cmp, V8_Fatal, c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)");
        }
        rt::check!(
            !Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj)"
        );
        // No slack left.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            builtin_properties_count.wrapping_add(3),
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"builtin_properties_count + 3 == obj->map()->GetInObjectProperties()");
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            instance_type,
            Map::instance_type(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"instance_type == obj->map()->instance_type()");
    }

    #[inline]
    pub unsafe fn TestJSObjectBasic(this: *mut Self) {
        let source: *const i8 = c"function A() {  this.a = 42;  this.d = 4.2;  this.o = this;}".as_ptr();
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            source,
        );
        let func = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::GetGlobal_JSFunction(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"A".as_ptr(),
        );
        // Zero instances were created so far.
        rt::check!(
            !JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!func->has_initial_map()"
        );
        let new_A_script = Self::v8_compile(this, c"new A();".as_ptr());
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_A_script));
        rt::check!(
            JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"func->has_initial_map()"
        );
        let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // One instance created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 1,
            Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        let _cmp = CmpLTImpl_i32_i32(
            5,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"5 < obj->map()->GetInObjectProperties()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(42),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), 0),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        let _cmp = CmpEQImpl_f64_f64(4.2, GetDoubleFieldValue(obj.internal_op_deref_const_6bcd5(), 1));
        rt::check!(_cmp, V8_Fatal, c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<JSObject>(
            obj.internal_op_deref_const_6bcd5(),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), 2),
        );
        rt::check!(_cmp, V8_Fatal, c"*obj == GetFieldValue(*obj, 2)");
        rt::check!(
            Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        // Create several objects to complete the tracking.
        for _ in 1..Map::kGenerousAllocationCount {
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_A_script));
            let _cmp = CmpEQImpl_bool_bool(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                Self::IsObjectShrinkable(this, tmp.internal_op_deref_const_6bcd5()),
            );
            rt::check!(_cmp, V8_Fatal, c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)");
        }
        rt::check!(
            !Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj)"
        );
        // No slack left.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn TestJSObjectComplex(this: *mut Self) {
        let source: *const i8 = c"function A(n) {  if (n > 0) this.a = 42;  if (n > 1) this.d = 4.2;  if (n > 2) this.o1 = this;  if (n > 3) this.o2 = this;  if (n > 4) this.o3 = this;  if (n > 5) this.o4 = this;}".as_ptr();
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            source,
        );
        let func = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::GetGlobal_JSFunction(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"A".as_ptr(),
        );
        // Zero instances were created so far.
        rt::check!(
            !JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!func->has_initial_map()"
        );
        let mut obj1 = Self::CompileRunI_JSObject(this, c"new A(1);".as_ptr());
        let mut obj3 = Self::CompileRunI_JSObject(this, c"new A(3);".as_ptr());
        let mut obj5 = Self::CompileRunI_JSObject(this, c"new A(5);".as_ptr());
        rt::check!(
            JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"func->has_initial_map()"
        );
        let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // Three instances created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 3,
            Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 3 == initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        let _cmp = CmpLTImpl_i32_i32(
            5,
            Map::GetInObjectProperties(
                HeapObject::map(obj3.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"5 < obj3->map()->GetInObjectProperties()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(42),
            GetFieldValue(obj3.internal_op_deref_const_6bcd5(), 0),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == GetFieldValue(*obj3, 0)");
        let _cmp = CmpEQImpl_f64_f64(4.2, GetDoubleFieldValue(obj3.internal_op_deref_const_6bcd5(), 1));
        rt::check!(_cmp, V8_Fatal, c"4.2 == GetDoubleFieldValue(*obj3, 1)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<JSObject>(
            obj3.internal_op_deref_const_6bcd5(),
            GetFieldValue(obj3.internal_op_deref_const_6bcd5(), 2),
        );
        rt::check!(_cmp, V8_Fatal, c"*obj3 == GetFieldValue(*obj3, 2)");
        rt::check!(
            Self::IsObjectShrinkable(this, obj1.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj1)"
        );
        rt::check!(
            Self::IsObjectShrinkable(this, obj3.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj3)"
        );
        rt::check!(
            Self::IsObjectShrinkable(this, obj5.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj5)"
        );
        // Create several objects to complete the tracking.
        for _ in 3..Map::kGenerousAllocationCount {
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
                this as *mut TestWithNativeContext,
                c"new A(3);".as_ptr(),
            );
        }
        rt::check!(
            !Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // obj1 and obj2 stays shrinkable because we don't clear unused fields.
        rt::check!(
            Self::IsObjectShrinkable(this, obj1.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj1)"
        );
        rt::check!(
            Self::IsObjectShrinkable(this, obj3.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj3)"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, obj5.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj5)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            5,
            Map::GetInObjectProperties(
                HeapObject::map(obj1.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"5 == obj1->map()->GetInObjectProperties()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            Map::UnusedPropertyFields(
                HeapObject::map(obj1.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == obj1->map()->UnusedPropertyFields()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            5,
            Map::GetInObjectProperties(
                HeapObject::map(obj3.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"5 == obj3->map()->GetInObjectProperties()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            Map::UnusedPropertyFields(
                HeapObject::map(obj3.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == obj3->map()->UnusedPropertyFields()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            5,
            Map::GetInObjectProperties(
                HeapObject::map(obj5.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"5 == obj5->map()->GetInObjectProperties()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Map::UnusedPropertyFields(
                HeapObject::map(obj5.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == obj5->map()->UnusedPropertyFields()");
        // Since slack tracking is complete, the new objects should not be
        // shrinkable.
        obj1 = Self::CompileRunI_JSObject(this, c"new A(1);".as_ptr());
        obj3 = Self::CompileRunI_JSObject(this, c"new A(3);".as_ptr());
        obj5 = Self::CompileRunI_JSObject(this, c"new A(5);".as_ptr());
        rt::check!(
            !Self::IsObjectShrinkable(this, obj1.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj1)"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, obj3.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj3)"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, obj5.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj5)"
        );
    }

    #[inline]
    pub unsafe fn TestJSGeneratorObjectBasic(this: *mut Self) {
        let source: *const i8 = c"function* A() {  var i = 0;  while(true) {    yield i++;  }};function CreateGenerator() {  var o = A();  o.a = 42;  o.d = 4.2;  o.o = o;  return o;}".as_ptr();
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            source,
        );
        let func = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::GetGlobal_JSFunction(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"A".as_ptr(),
        );
        // Zero instances were created so far.
        rt::check!(
            !JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!func->has_initial_map()"
        );
        let new_A_script = Self::v8_compile(this, c"CreateGenerator();".as_ptr());
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_A_script));
        rt::check!(
            JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"func->has_initial_map()"
        );
        let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // One instance created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 1,
            Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        let _cmp = CmpLTImpl_i32_i32(
            5,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"5 < obj->map()->GetInObjectProperties()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(42),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), 0),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        let _cmp = CmpEQImpl_f64_f64(4.2, GetDoubleFieldValue(obj.internal_op_deref_const_6bcd5(), 1));
        rt::check!(_cmp, V8_Fatal, c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<JSObject>(
            obj.internal_op_deref_const_6bcd5(),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), 2),
        );
        rt::check!(_cmp, V8_Fatal, c"*obj == GetFieldValue(*obj, 2)");
        rt::check!(
            Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        // Create several objects to complete the tracking.
        for _ in 1..Map::kGenerousAllocationCount {
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_A_script));
            let _cmp = CmpEQImpl_bool_bool(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                Self::IsObjectShrinkable(this, tmp.internal_op_deref_const_6bcd5()),
            );
            rt::check!(_cmp, V8_Fatal, c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)");
        }
        rt::check!(
            !Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj)"
        );
        // No slack left.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn TestSubclassBasicNoBaseClassInstances(this: *mut Self) {
        // Check that base class' and subclass' slack tracking do not interfere with
        // each other.
        // In this test we never create base class instances.

        let source: *const i8 = c"'use strict';class A {  constructor(...args) {    this.aa = 42;    this.ad = 4.2;    this.ao = this;  }};class B extends A {  constructor(...args) {    super(...args);    this.ba = 142;    this.bd = 14.2;    this.bo = this;  }};".as_ptr();
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            source,
        );
        let a_func = Self::GetLexical_JSFunction(this, c"A".as_ptr());
        let b_func = Self::GetLexical_JSFunction(this, c"B".as_ptr());
        // Zero instances were created so far.
        rt::check!(
            !JSFunction::has_initial_map(a_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!a_func->has_initial_map()"
        );
        rt::check!(
            !JSFunction::has_initial_map(b_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!b_func->has_initial_map()"
        );
        let new_B_script = Self::v8_compile(this, c"new B();".as_ptr());
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_B_script));
        rt::check!(
            JSFunction::has_initial_map(a_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"a_func->has_initial_map()"
        );
        let a_initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(a_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        rt::check!(
            JSFunction::has_initial_map(b_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"b_func->has_initial_map()"
        );
        let b_initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(b_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // Zero instances of A created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart,
            Map::construction_counter(a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart == a_initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // One instance of B created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 1,
            Map::construction_counter(b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == b_initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // There must be at least some slack.
        let _cmp = CmpLTImpl_i32_i32(
            10,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"10 < obj->map()->GetInObjectProperties()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(42),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), 0),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == GetFieldValue(*obj, 0)");
        let _cmp = CmpEQImpl_f64_f64(4.2, GetDoubleFieldValue(obj.internal_op_deref_const_6bcd5(), 1));
        rt::check!(_cmp, V8_Fatal, c"4.2 == GetDoubleFieldValue(*obj, 1)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<JSObject>(
            obj.internal_op_deref_const_6bcd5(),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), 2),
        );
        rt::check!(_cmp, V8_Fatal, c"*obj == GetFieldValue(*obj, 2)");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(142),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), 3),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(142) == GetFieldValue(*obj, 3)");
        let _cmp = CmpEQImpl_f64_f64(14.2, GetDoubleFieldValue(obj.internal_op_deref_const_6bcd5(), 4));
        rt::check!(_cmp, V8_Fatal, c"14.2 == GetDoubleFieldValue(*obj, 4)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<JSObject>(
            obj.internal_op_deref_const_6bcd5(),
            GetFieldValue(obj.internal_op_deref_const_6bcd5(), 5),
        );
        rt::check!(_cmp, V8_Fatal, c"*obj == GetFieldValue(*obj, 5)");
        rt::check!(
            Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        // Create several subclass instances to complete the tracking.
        for _ in 1..Map::kGenerousAllocationCount {
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"b_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_B_script));
            let _cmp = CmpEQImpl_bool_bool(
                Map::IsInobjectSlackTrackingInProgress(
                    b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                Self::IsObjectShrinkable(this, tmp.internal_op_deref_const_6bcd5()),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"b_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        rt::check!(
            !Map::IsInobjectSlackTrackingInProgress(
                b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"!b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj)"
        );
        // Zero instances of A created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart,
            Map::construction_counter(a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart == a_initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // No slack left.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            6,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"6 == obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn TestSubclassBasic(this: *mut Self) {
        // Check that base class' and subclass' slack tracking do not interfere with
        // each other.
        // In this test we first create enough base class instances to complete
        // the slack tracking and then proceed creating subclass instances.

        let source: *const i8 = c"'use strict';class A {  constructor(...args) {    this.aa = 42;    this.ad = 4.2;    this.ao = this;  }};class B extends A {  constructor(...args) {    super(...args);    this.ba = 142;    this.bd = 14.2;    this.bo = this;  }};".as_ptr();
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            source,
        );
        let a_func = Self::GetLexical_JSFunction(this, c"A".as_ptr());
        let b_func = Self::GetLexical_JSFunction(this, c"B".as_ptr());
        // Zero instances were created so far.
        rt::check!(
            !JSFunction::has_initial_map(a_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!a_func->has_initial_map()"
        );
        rt::check!(
            !JSFunction::has_initial_map(b_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!b_func->has_initial_map()"
        );
        let new_A_script = Self::v8_compile(this, c"new A();".as_ptr());
        let new_B_script = Self::v8_compile(this, c"new B();".as_ptr());
        let a_obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_A_script));
        let b_obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_B_script));
        rt::check!(
            JSFunction::has_initial_map(a_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"a_func->has_initial_map()"
        );
        let a_initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(a_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        rt::check!(
            JSFunction::has_initial_map(b_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"b_func->has_initial_map()"
        );
        let b_initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(b_func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        // One instance of a base class created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 1,
            Map::construction_counter(a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == a_initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // One instance of a subclass created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 1,
            Map::construction_counter(b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == b_initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create several base class instances to complete the tracking.
        for _ in 1..Map::kGenerousAllocationCount {
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"a_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_A_script));
            let _cmp = CmpEQImpl_bool_bool(
                Map::IsInobjectSlackTrackingInProgress(
                    a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                Self::IsObjectShrinkable(this, tmp.internal_op_deref_const_6bcd5()),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"a_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        rt::check!(
            !Map::IsInobjectSlackTrackingInProgress(
                a_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"!a_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, a_obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*a_obj)"
        );
        // No slack left.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            Map::GetInObjectProperties(
                HeapObject::map(a_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == a_obj->map()->GetInObjectProperties()");
        // There must be at least some slack.
        let _cmp = CmpLTImpl_i32_i32(
            10,
            Map::GetInObjectProperties(
                HeapObject::map(b_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"10 < b_obj->map()->GetInObjectProperties()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(42),
            GetFieldValue(b_obj.internal_op_deref_const_6bcd5(), 0),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(42) == GetFieldValue(*b_obj, 0)");
        let _cmp = CmpEQImpl_f64_f64(4.2, GetDoubleFieldValue(b_obj.internal_op_deref_const_6bcd5(), 1));
        rt::check!(_cmp, V8_Fatal, c"4.2 == GetDoubleFieldValue(*b_obj, 1)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<JSObject>(
            b_obj.internal_op_deref_const_6bcd5(),
            GetFieldValue(b_obj.internal_op_deref_const_6bcd5(), 2),
        );
        rt::check!(_cmp, V8_Fatal, c"*b_obj == GetFieldValue(*b_obj, 2)");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(
            Smi::FromInt(142),
            GetFieldValue(b_obj.internal_op_deref_const_6bcd5(), 3),
        );
        rt::check!(_cmp, V8_Fatal, c"Smi::FromInt(142) == GetFieldValue(*b_obj, 3)");
        let _cmp = CmpEQImpl_f64_f64(14.2, GetDoubleFieldValue(b_obj.internal_op_deref_const_6bcd5(), 4));
        rt::check!(_cmp, V8_Fatal, c"14.2 == GetDoubleFieldValue(*b_obj, 4)");
        let _cmp = base_CmpEQImpl_T_Tagged_Object_ref_424_b0a97::<JSObject>(
            b_obj.internal_op_deref_const_6bcd5(),
            GetFieldValue(b_obj.internal_op_deref_const_6bcd5(), 5),
        );
        rt::check!(_cmp, V8_Fatal, c"*b_obj == GetFieldValue(*b_obj, 5)");
        rt::check!(
            Self::IsObjectShrinkable(this, b_obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"IsObjectShrinkable(*b_obj)"
        );
        // Create several subclass instances to complete the tracking.
        for _ in 1..Map::kGenerousAllocationCount {
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"b_initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Self::RunI_JSObject(this, new_B_script));
            let _cmp = CmpEQImpl_bool_bool(
                Map::IsInobjectSlackTrackingInProgress(
                    b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                Self::IsObjectShrinkable(this, tmp.internal_op_deref_const_6bcd5()),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"b_initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)"
            );
        }
        rt::check!(
            !Map::IsInobjectSlackTrackingInProgress(
                b_initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"!b_initial_map->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            !Self::IsObjectShrinkable(this, b_obj.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"!IsObjectShrinkable(*b_obj)"
        );
        // No slack left.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            6,
            Map::GetInObjectProperties(
                HeapObject::map(b_obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"6 == b_obj->map()->GetInObjectProperties()");
    }

    #[inline]
    pub unsafe fn TestSubclassObjectBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            c"Object".as_ptr(),
            c"true".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            c"Object".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A3".as_ptr(),
            instance_types::JS_OBJECT_TYPE,
            c"Object".as_ptr(),
            c"'some string'".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassFunctionBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            c"Function".as_ptr(),
            c"'return 153;'".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_FUNCTION_TYPE,
            c"Function".as_ptr(),
            c"'this.a = 44;'".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassBooleanBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Boolean".as_ptr(),
            c"true".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Boolean".as_ptr(),
            c"false".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassErrorBuiltin(this: *mut Self) {
        let first_field: i32 = 3;
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"Error".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"EvalError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A3".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"RangeError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A4".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"ReferenceError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A5".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"SyntaxError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A6".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"TypeError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A7".as_ptr(),
            instance_types::JS_ERROR_TYPE,
            c"URIError".as_ptr(),
            c"'err'".as_ptr(),
            first_field,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassNumberBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Number".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"Number".as_ptr(),
            c"4.2".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassDateBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_DATE_TYPE,
            c"Date".as_ptr(),
            c"123456789".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassStringBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"String".as_ptr(),
            c"'some string'".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE,
            c"String".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassRegExpBuiltin(this: *mut Self) {
        let first_field: i32 = 1;
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_REG_EXP_TYPE,
            c"RegExp".as_ptr(),
            c"'o(..)h', 'g'".as_ptr(),
            first_field,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassArrayBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_ARRAY_TYPE,
            c"Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassTypedArrayBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"AUint8".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint8Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AInt8".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Int8Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AUint16".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint16Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AInt16".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Int16Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AUint32".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint32Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AInt32".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Int32Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"ABigUint64".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"BigUint64Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"ABigInt64".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"BigInt64Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AUint8Clamped".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Uint8ClampedArray".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AFloat32".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float32Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AFloat64".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float64Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"AFloat16".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE,
            c"Float16Array".as_ptr(),
            c"42".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassCollectionBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_SET_TYPE,
            c"Set".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_MAP_TYPE,
            c"Map".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A3".as_ptr(),
            instance_types::JS_WEAK_SET_TYPE,
            c"WeakSet".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A4".as_ptr(),
            instance_types::JS_WEAK_MAP_TYPE,
            c"WeakMap".as_ptr(),
            rt::EMPTY.as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassArrayBufferBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
            this,
            c"A1".as_ptr(),
            instance_types::JS_ARRAY_BUFFER_TYPE,
            c"ArrayBuffer".as_ptr(),
            c"42".as_ptr(),
            0,
        );
        Self::TestSubclassBuiltin(
            this,
            c"A2".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE,
            c"DataView".as_ptr(),
            c"new ArrayBuffer(42)".as_ptr(),
            0,
        );
    }

    #[inline]
    pub unsafe fn TestSubclassPromiseBuiltin(this: *mut Self) {
        Self::TestSubclassBuiltin(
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
pub struct InObjectSlackTrackingTest_JSObjectBasic_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSObjectBasic_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasic_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasic_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasic_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasic_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasic_Test),
    pub Setup: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_JSObjectBasic_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_JSObjectBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_JSObjectBasic_Test_vtable {
        destroy: InObjectSlackTrackingTest_JSObjectBasic_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_JSObjectBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_JSObjectBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_JSObjectBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_JSObjectBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestJSObjectBasic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_JSObjectBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_JSObjectBasic_Test_test_info_() {
    *InObjectSlackTrackingTest_JSObjectBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6f3a_66f3a);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSObjectBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    724,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                724,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                724,
            ),
            __Cr_unique_ptr_6f3a_66f3a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_JSObjectBasic_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_JSObjectBasic_Test>::internal_new_8d24c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_JSObjectBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestJSObjectBasic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9e9d_49e9d);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSObjectBasicNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    726,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                726,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                726,
            ),
            __Cr_unique_ptr_9e9d_49e9d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test>::internal_new_525dd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_JSObjectBasicNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSObjectComplex_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSObjectComplex_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplex_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplex_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplex_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplex_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplex_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_JSObjectComplex_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_JSObjectComplex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_JSObjectComplex_Test_vtable {
        destroy: InObjectSlackTrackingTest_JSObjectComplex_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_JSObjectComplex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_JSObjectComplex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_JSObjectComplex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_JSObjectComplex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestJSObjectComplex(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_JSObjectComplex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_JSObjectComplex_Test_test_info_() {
    *InObjectSlackTrackingTest_JSObjectComplex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a027);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSObjectComplex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    732,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                732,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                732,
            ),
            unique_ptr_a027::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_JSObjectComplex_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_JSObjectComplex_Test>::internal_new_ccde0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_JSObjectComplex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestJSObjectComplex(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ec37_fec37);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSObjectComplexNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    734,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                734,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                734,
            ),
            __Cr_unique_ptr_ec37_fec37::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test,
                >::internal_new_02b20());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_JSObjectComplexNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test_vtable {
        destroy: InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestJSGeneratorObjectBasic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test_test_info_() {
    *InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b4fe);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGeneratorObjectBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    740,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                740,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                740,
            ),
            unique_ptr_b4fe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test>::internal_new_feb93(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_JSGeneratorObjectBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestJSGeneratorObjectBasic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5a4a);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"JSGeneratorObjectBasicNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    744,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                744,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                744,
            ),
            unique_ptr_5a4a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test,
                >::internal_new_a8fb2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_JSGeneratorObjectBasicNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassBasicNoBaseClassInstances(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33ee);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassBasicNoBaseClassInstances".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    750,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                750,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                750,
            ),
            unique_ptr_33ee::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test,
                >::internal_new_54886());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstances_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassBasicNoBaseClassInstances(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8400);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassBasicNoBaseClassInstancesNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    755,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                755,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                755,
            ),
            unique_ptr_8400::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test,
                >::internal_new_adc8f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassBasicNoBaseClassInstancesNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBasic_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBasic_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasic_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasic_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasic_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasic_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasic_Test),
    pub Setup: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassBasic_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassBasic_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassBasic_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassBasic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassBasic_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4475);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    761,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                761,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                761,
            ),
            unique_ptr_4475::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassBasic_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassBasic_Test>::internal_new_3e3d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassBasic(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad2d);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassBasicNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    763,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                763,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                763,
            ),
            unique_ptr_ad2d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test>::internal_new_05937(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassBasicNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_Subclasses_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_Subclasses_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_Subclasses_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_Subclasses_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_Subclasses_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_Subclasses_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_Subclasses_Test),
    pub Setup: unsafe fn(*mut InObjectSlackTrackingTest_Subclasses_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_Subclasses_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_Subclasses_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_Subclasses_Test_vtable {
        destroy: InObjectSlackTrackingTest_Subclasses_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_Subclasses_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_Subclasses_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_Subclasses_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_Subclasses_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hierarchy_desc = vector_i32::new();
        let _hierarchy_desc = rt::guard(&raw mut hierarchy_desc);
        vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 50);
        vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 128);
        InObjectSlackTrackingTest::TestSubclassChain(this as *mut InObjectSlackTrackingTest, &raw const hierarchy_desc);
    }
}

pub static InObjectSlackTrackingTest_Subclasses_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_Subclasses_Test_test_info_() {
    *InObjectSlackTrackingTest_Subclasses_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_85c9_885c9);
            string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Subclasses".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        769,
                    );
                    t_2.live()
                },
                GetTypeId_InObjectSlackTrackingTest(),
                SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    769,
                ),
                SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                    769,
                ),
                __Cr_unique_ptr_85c9_885c9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_Subclasses_Test>>(
                        TestFactoryImpl::<InObjectSlackTrackingTest_Subclasses_Test>::internal_new_8c3c7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl InObjectSlackTrackingTest_Subclasses_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_LongSubclassChain1_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_LongSubclassChain1_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain1_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain1_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain1_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain1_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain1_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_LongSubclassChain1_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_LongSubclassChain1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_LongSubclassChain1_Test_vtable {
        destroy: InObjectSlackTrackingTest_LongSubclassChain1_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_LongSubclassChain1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_LongSubclassChain1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_LongSubclassChain1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_LongSubclassChain1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hierarchy_desc = vector_i32::new();
        let _hierarchy_desc = rt::guard(&raw mut hierarchy_desc);
        for i in 0..7i32 {
            vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, i.wrapping_mul(10));
        }
        InObjectSlackTrackingTest::TestSubclassChain(this as *mut InObjectSlackTrackingTest, &raw const hierarchy_desc);
    }
}

pub static InObjectSlackTrackingTest_LongSubclassChain1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_LongSubclassChain1_Test_test_info_() {
    *InObjectSlackTrackingTest_LongSubclassChain1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4ac6);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LongSubclassChain1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    776,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                776,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                776,
            ),
            unique_ptr_4ac6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_LongSubclassChain1_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_LongSubclassChain1_Test>::internal_new_5b8b5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_LongSubclassChain1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_LongSubclassChain2_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_LongSubclassChain2_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain2_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain2_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain2_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain2_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain2_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_LongSubclassChain2_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_LongSubclassChain2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_LongSubclassChain2_Test_vtable {
        destroy: InObjectSlackTrackingTest_LongSubclassChain2_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_LongSubclassChain2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_LongSubclassChain2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_LongSubclassChain2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_LongSubclassChain2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hierarchy_desc = vector_i32::new();
        let _hierarchy_desc = rt::guard(&raw mut hierarchy_desc);
        vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 10);
        for _ in 0..42i32 {
            vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 0);
        }
        vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 230);
        InObjectSlackTrackingTest::TestSubclassChain(this as *mut InObjectSlackTrackingTest, &raw const hierarchy_desc);
    }
}

pub static InObjectSlackTrackingTest_LongSubclassChain2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_LongSubclassChain2_Test_test_info_() {
    *InObjectSlackTrackingTest_LongSubclassChain2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d39);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LongSubclassChain2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    784,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                784,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                784,
            ),
            unique_ptr_6d39::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_LongSubclassChain2_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_LongSubclassChain2_Test>::internal_new_551f1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_LongSubclassChain2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_LongSubclassChain3_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_LongSubclassChain3_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain3_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain3_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain3_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain3_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain3_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_LongSubclassChain3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_LongSubclassChain3_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_LongSubclassChain3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_LongSubclassChain3_Test_vtable {
        destroy: InObjectSlackTrackingTest_LongSubclassChain3_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_LongSubclassChain3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_LongSubclassChain3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_LongSubclassChain3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_LongSubclassChain3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hierarchy_desc = vector_i32::new();
        let _hierarchy_desc = rt::guard(&raw mut hierarchy_desc);
        for _ in 0..42i32 {
            vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 5);
        }
        InObjectSlackTrackingTest::TestSubclassChain(this as *mut InObjectSlackTrackingTest, &raw const hierarchy_desc);
    }
}

pub static InObjectSlackTrackingTest_LongSubclassChain3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_LongSubclassChain3_Test_test_info_() {
    *InObjectSlackTrackingTest_LongSubclassChain3_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c70);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LongSubclassChain3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    794,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                794,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                794,
            ),
            unique_ptr_3c70::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_LongSubclassChain3_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_LongSubclassChain3_Test>::internal_new_d44b2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_LongSubclassChain3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test_vtable {
        destroy: InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut hierarchy_desc = vector_i32::new();
        let _hierarchy_desc = rt::guard(&raw mut hierarchy_desc);
        let kNoOverflowCount: i32 = 5;
        for _ in 0..kNoOverflowCount {
            vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 50);
        }
        // In this class we are going to have properties in the backing store.
        vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 100);
        InObjectSlackTrackingTest::CreateClassHierarchy(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
        );
        // For the last class in the hierarchy we need different checks.
        {
            let cur_class = kNoOverflowCount;
            rt::local!(class_name, string);
            GetClassName(class_name, cur_class);
            let _class_name = rt::guard(class_name);
            // Create |class_name| objects and check slack tracking.
            let new_script =
                InObjectSlackTrackingTest::GetNewObjectScript(this as *mut InObjectSlackTrackingTest, class_name);
            let func = InObjectSlackTrackingTest::GetLexical_JSFunction_string_ref(
                this as *mut InObjectSlackTrackingTest,
                class_name,
            );
            let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(InObjectSlackTrackingTest::RunI_JSObject(
                this as *mut InObjectSlackTrackingTest,
                new_script,
            ));
            rt::check!(
                JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"func->has_initial_map()"
            );
            let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                JSFunction::initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            // There must be no slack left.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                JSObject::kMaxInstanceSize,
                Map::instance_size(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"JSObject::kMaxInstanceSize == obj->map()->instance_size()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                kMaxInobjectProperties,
                Map::GetInObjectProperties(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"kMaxInobjectProperties == obj->map()->GetInObjectProperties()");
            // One instance was created.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                Map::kSlackTrackingCounterStart - 1,
                Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()");
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for _ in 1..Map::kGenerousAllocationCount {
                rt::check!(
                    Map::IsInobjectSlackTrackingInProgress(
                        initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    ),
                    V8_Fatal,
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(InObjectSlackTrackingTest::RunI_JSObject(
                    this as *mut InObjectSlackTrackingTest,
                    new_script,
                ));
                rt::check!(
                    !InObjectSlackTrackingTest::IsObjectShrinkable(
                        this as *mut InObjectSlackTrackingTest,
                        tmp.internal_op_deref_const_6bcd5()
                    ),
                    V8_Fatal,
                    c"!IsObjectShrinkable(*tmp)"
                );
            }
            rt::check!(
                !Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            rt::check!(
                !InObjectSlackTrackingTest::IsObjectShrinkable(
                    this as *mut InObjectSlackTrackingTest,
                    obj.internal_op_deref_const_6bcd5()
                ),
                V8_Fatal,
                c"!IsObjectShrinkable(*obj)"
            );
            // No slack left.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                kMaxInobjectProperties,
                Map::GetInObjectProperties(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"kMaxInobjectProperties == obj->map()->GetInObjectProperties()");
        }
        // The other classes in the hierarchy are not affected.
        InObjectSlackTrackingTest::TestClassHierarchy(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
            kNoOverflowCount,
        );
    }
}

pub static InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test_test_info_() {
    *InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2bff);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InobjectPropetiesCountOverflowInSubclass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    802,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                802,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                802,
            ),
            unique_ptr_2bff::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test,
                >::internal_new_f2ce3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_InobjectPropetiesCountOverflowInSubclass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test_vtable {
        destroy: InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(os, ostringstream);
        ostringstream::ctor(os);
        let _os = rt::guard(os);
        // An index key does not require space in the property backing store.
        // Allocate for non-index key.
        // Do not allocate for index key.
        // Do not allocate for index key.
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"(function() {\n  function f() {\n    var o = {\n      '-1': 42,\n      1: 42,\n      '2': 42\n    };\n    return o;\n  }\n\n  return f();\n} )();".as_ptr());
        InObjectSlackTrackingTest::CheckExpectedProperties(this as *mut InObjectSlackTrackingTest, 1, os);
        // Avoid over-/under-allocation for computed property names.
        // Do not allocate for index key.
        // Do not allocate for index key.
        // Allocate for property with computed name.
        // Do not allocate for index key.
        // Do not allocate for index key.
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"(function() {\n  'use strict';\n  function f(x) {\n    var o = {\n      1: 42,\n      '2': 42,\n      [x]: 42,\n      3: 42,\n      '4': 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        InObjectSlackTrackingTest::CheckExpectedProperties(this as *mut InObjectSlackTrackingTest, 1, os);
        // Conversion to index key.
        // Do not allocate for index key.
        // Do not allocate for index key.
        // Allocate for property with computed name.
        // Do not allocate for index key.
        // Do not allocate for index key.
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"(function() {\n  function f(x) {\n    var o = {\n      1: 42,\n      '2': 42,\n      [x]: 42,\n      3: 42,\n      get 12() {}\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        InObjectSlackTrackingTest::CheckExpectedProperties(this as *mut InObjectSlackTrackingTest, 1, os);
        op_shl_char_traits_i8_i8_ptr(
            os as *mut ostream,
            c"(function() {\n  function f() {\n    var o = {};\n    return o;\n  }\n\n  return f();\n} )();".as_ptr(),
        );
        // Empty objects have slack for 4 properties.
        InObjectSlackTrackingTest::CheckExpectedProperties(this as *mut InObjectSlackTrackingTest, 4, os);
        // Allocate for constant property.
        // Allocate for property with computed name.
        // Allocate for constant property.
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      [x]: 42,\n      b: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        InObjectSlackTrackingTest::CheckExpectedProperties(this as *mut InObjectSlackTrackingTest, 3, os);
        // Allocate for constant property.
        // Do not allocate for __proto__.
        // Allocate for property with computed name.
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      __proto__: 42,\n      [x]: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        // __proto__ is not allocated in the backing store.
        InObjectSlackTrackingTest::CheckExpectedProperties(this as *mut InObjectSlackTrackingTest, 2, os);
        // Allocate for constant property.
        // Allocate for property with computed name.
        // Do not allocate for __proto__.
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"(function() {\n  function f(x) {\n    var o = {\n      a: 42,\n      [x]: 42,\n      __proto__: 42\n    };\n    return o;\n  }\n\n  var x = 'hello'\n\n  return f(x);\n} )();".as_ptr());
        InObjectSlackTrackingTest::CheckExpectedProperties(this as *mut InObjectSlackTrackingTest, 2, os);
    }
}

pub static InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test_test_info_() {
    *InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cb2e);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ObjectLiteralPropertyBackingStoreSize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    854,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                854,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                854,
            ),
            unique_ptr_cb2e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test,
                >::internal_new_66b6a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_ObjectLiteralPropertyBackingStoreSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SlowModeSubclass_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SlowModeSubclass_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SlowModeSubclass_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SlowModeSubclass_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SlowModeSubclass_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SlowModeSubclass_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SlowModeSubclass_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_SlowModeSubclass_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SlowModeSubclass_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SlowModeSubclass_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SlowModeSubclass_Test_vtable {
        destroy: InObjectSlackTrackingTest_SlowModeSubclass_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SlowModeSubclass_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SlowModeSubclass_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SlowModeSubclass_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SlowModeSubclass_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if (*v8_flags.p()).stress_concurrent_allocation.to_bool() {
            return;
        }
        let mut hierarchy_desc = vector_i32::new();
        let _hierarchy_desc = rt::guard(&raw mut hierarchy_desc);
        let kNoOverflowCount: i32 = 5;
        for _ in 0..kNoOverflowCount {
            vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 50);
        }
        // This class should go dictionary mode.
        vector_i32::__Cr_push_back_T_780bf(&raw mut hierarchy_desc, 1000);
        InObjectSlackTrackingTest::CreateClassHierarchy(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
        );
        // For the last class in the hierarchy we need different checks.
        {
            let cur_class = kNoOverflowCount;
            rt::local!(class_name, string);
            GetClassName(class_name, cur_class);
            let _class_name = rt::guard(class_name);
            // Create |class_name| objects and check slack tracking.
            let new_script =
                InObjectSlackTrackingTest::GetNewObjectScript(this as *mut InObjectSlackTrackingTest, class_name);
            let func = InObjectSlackTrackingTest::GetLexical_JSFunction_string_ref(
                this as *mut InObjectSlackTrackingTest,
                class_name,
            );
            let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(InObjectSlackTrackingTest::RunI_JSObject(
                this as *mut InObjectSlackTrackingTest,
                new_script,
            ));
            rt::check!(
                JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"func->has_initial_map()"
            );
            let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
                JSFunction::initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            // Object should go dictionary mode.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                JSObject::kHeaderSize,
                Map::instance_size(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"JSObject::kHeaderSize == obj->map()->instance_size()");
            rt::check!(
                Map::is_dictionary_map(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow()
                ),
                V8_Fatal,
                c"obj->map()->is_dictionary_map()"
            );
            // One instance was created.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                Map::kSlackTrackingCounterStart - 1,
                Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()");
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            // Create several instances to complete the tracking.
            for _ in 1..Map::kGenerousAllocationCount {
                rt::check!(
                    Map::IsInobjectSlackTrackingInProgress(
                        initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    ),
                    V8_Fatal,
                    c"initial_map->IsInobjectSlackTrackingInProgress()"
                );
                let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(InObjectSlackTrackingTest::RunI_JSObject(
                    this as *mut InObjectSlackTrackingTest,
                    new_script,
                ));
                rt::check!(
                    !InObjectSlackTrackingTest::IsObjectShrinkable(
                        this as *mut InObjectSlackTrackingTest,
                        tmp.internal_op_deref_const_6bcd5()
                    ),
                    V8_Fatal,
                    c"!IsObjectShrinkable(*tmp)"
                );
            }
            rt::check!(
                !Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"!initial_map->IsInobjectSlackTrackingInProgress()"
            );
            rt::check!(
                !InObjectSlackTrackingTest::IsObjectShrinkable(
                    this as *mut InObjectSlackTrackingTest,
                    obj.internal_op_deref_const_6bcd5()
                ),
                V8_Fatal,
                c"!IsObjectShrinkable(*obj)"
            );
            // Object should stay in dictionary mode.
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                JSObject::kHeaderSize,
                Map::instance_size(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"JSObject::kHeaderSize == obj->map()->instance_size()");
            rt::check!(
                Map::is_dictionary_map(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow()
                ),
                V8_Fatal,
                c"obj->map()->is_dictionary_map()"
            );
        }
        // The other classes in the hierarchy are not affected.
        InObjectSlackTrackingTest::TestClassHierarchy(
            this as *mut InObjectSlackTrackingTest,
            &raw const hierarchy_desc,
            kNoOverflowCount,
        );
    }
}

pub static InObjectSlackTrackingTest_SlowModeSubclass_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SlowModeSubclass_Test_test_info_() {
    *InObjectSlackTrackingTest_SlowModeSubclass_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6416);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SlowModeSubclass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    972,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                972,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                972,
            ),
            unique_ptr_6416::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SlowModeSubclass_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SlowModeSubclass_Test>::internal_new_8d11f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SlowModeSubclass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassObjectBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassObjectBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltin_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassObjectBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassObjectBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassObjectBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassObjectBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassObjectBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassObjectBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassObjectBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassObjectBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassObjectBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassObjectBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassObjectBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassObjectBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_818e);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassObjectBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1027,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1027,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1027,
            ),
            unique_ptr_818e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassObjectBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassObjectBuiltin_Test>::internal_new_18b7e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassObjectBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassObjectBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1e9);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassObjectBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1031,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1031,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1031,
            ),
            unique_ptr_c1e9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test,
                >::internal_new_e913a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassObjectBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassFunctionBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b1e7);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassFunctionBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1037,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1037,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1037,
            ),
            unique_ptr_b1e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test>::internal_new_940ed(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassFunctionBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassFunctionBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f278_7f278);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassFunctionBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1041,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1041,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1041,
            ),
            __Cr_unique_ptr_f278_7f278::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test,
                >::internal_new_211f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassFunctionBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassBooleanBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bcd8);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassBooleanBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1047,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1047,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1047,
            ),
            unique_ptr_bcd8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test>::internal_new_67e63(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassBooleanBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassBooleanBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4163);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassBooleanBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1051,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1051,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1051,
            ),
            unique_ptr_4163::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test,
                >::internal_new_2dbdb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassBooleanBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassErrorBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassErrorBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltin_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassErrorBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassErrorBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassErrorBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassErrorBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassErrorBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassErrorBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassErrorBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassErrorBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassErrorBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassErrorBuiltin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassErrorBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassErrorBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4aad);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassErrorBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1057,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1057,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1057,
            ),
            unique_ptr_4aad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassErrorBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassErrorBuiltin_Test>::internal_new_479b5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassErrorBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassErrorBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f51);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassErrorBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1061,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1061,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1061,
            ),
            unique_ptr_1f51::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test,
                >::internal_new_3b971());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassErrorBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassNumberBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassNumberBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltin_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassNumberBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassNumberBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassNumberBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassNumberBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassNumberBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassNumberBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassNumberBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassNumberBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassNumberBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassNumberBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassNumberBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassNumberBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_744a);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassNumberBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1067,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1067,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1067,
            ),
            unique_ptr_744a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassNumberBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassNumberBuiltin_Test>::internal_new_62275(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassNumberBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassNumberBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc98);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassNumberBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1071,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1071,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1071,
            ),
            unique_ptr_dc98::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test,
                >::internal_new_485e1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassNumberBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassDateBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassDateBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltin_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassDateBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassDateBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassDateBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassDateBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassDateBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassDateBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassDateBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassDateBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassDateBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassDateBuiltin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassDateBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassDateBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_190d);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassDateBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1077,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1077,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1077,
            ),
            unique_ptr_190d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassDateBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassDateBuiltin_Test>::internal_new_95609(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassDateBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassDateBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99d7);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassDateBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1081,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1081,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1081,
            ),
            unique_ptr_99d7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test,
                >::internal_new_3210b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassDateBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassStringBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassStringBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltin_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassStringBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassStringBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassStringBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassStringBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassStringBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassStringBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassStringBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassStringBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassStringBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassStringBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassStringBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassStringBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5b70);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassStringBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1087,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1087,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1087,
            ),
            unique_ptr_5b70::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassStringBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassStringBuiltin_Test>::internal_new_0c2f1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassStringBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassStringBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b39c);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassStringBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1091,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1091,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1091,
            ),
            unique_ptr_b39c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test,
                >::internal_new_77596());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassStringBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassRegExpBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_11a9);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassRegExpBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1097,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1097,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1097,
            ),
            unique_ptr_11a9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test>::internal_new_05f16(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassRegExpBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassRegExpBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f1c);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassRegExpBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1101,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1101,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1101,
            ),
            unique_ptr_6f1c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test,
                >::internal_new_7251f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassRegExpBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassArrayBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassArrayBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltin_Test),
    pub Setup:
        unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassArrayBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassArrayBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassArrayBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassArrayBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassArrayBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassArrayBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassArrayBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassArrayBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassArrayBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassArrayBuiltin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassArrayBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassArrayBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab1c);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassArrayBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1107,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1107,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1107,
            ),
            unique_ptr_ab1c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassArrayBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassArrayBuiltin_Test>::internal_new_9008e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassArrayBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassArrayBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_cabf_ecabf);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassArrayBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1111,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1111,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1111,
            ),
            __Cr_unique_ptr_cabf_ecabf::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test,
                >::internal_new_e71f3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassArrayBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassTypedArrayBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d531);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassTypedArrayBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1117,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1117,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1117,
            ),
            unique_ptr_d531::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test>::internal_new_038dc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassTypedArrayBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassTypedArrayBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_08bd);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassTypedArrayBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1121,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1121,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1121,
            ),
            unique_ptr_08bd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test,
                >::internal_new_35e14());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassTypedArrayBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassCollectionBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6e4);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassCollectionBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1127,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1127,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1127,
            ),
            unique_ptr_c6e4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test>::internal_new_1df7c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassCollectionBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassCollectionBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_674b);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassCollectionBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1131,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1131,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1131,
            ),
            unique_ptr_674b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test,
                >::internal_new_cee69());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassCollectionBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassArrayBufferBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57e2);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassArrayBufferBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1137,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1137,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1137,
            ),
            unique_ptr_57e2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test,
                >::internal_new_510c5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassArrayBufferBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassArrayBufferBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a9d9);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassArrayBufferBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1141,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1141,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1141,
            ),
            unique_ptr_a9d9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test,
                >::internal_new_45d97());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassArrayBufferBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InObjectSlackTrackingTest::TestSubclassPromiseBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1ae);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassPromiseBuiltin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1147,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1147,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1147,
            ),
            unique_ptr_c1ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test>>(
                    TestFactoryImpl::<InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test>::internal_new_b928f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassPromiseBuiltin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_inline_new, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_inline_new, &raw mut (*v8_flags.p()).inline_new, false);
        let _no_inline_new = rt::guard(no_inline_new);
        Heap::DisableInlineAllocation(Isolate::heap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        ));
        InObjectSlackTrackingTest::TestSubclassPromiseBuiltin(this as *mut InObjectSlackTrackingTest);
    }
}

pub static InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0449);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassPromiseBuiltinNoInlineNew".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1151,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1151,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1151,
            ),
            unique_ptr_0449::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test,
                >::internal_new_acde4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassPromiseBuiltinNoInlineNew_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test_vtable {
        destroy: InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"Object.setPrototypeOf(B, A);\nfunction A() {\n  this.a0 = 0;\n  this.a1 = 1;\n  this.a2 = 1;\n  this.a3 = 1;\n  this.a4 = 1;\n  this.a5 = 1;\n  this.a6 = 1;\n  this.a7 = 1;\n  this.a8 = 1;\n  this.a9 = 1;\n  this.a10 = 1;\n  this.a11 = 1;\n  this.a12 = 1;\n  this.a13 = 1;\n  this.a14 = 1;\n  this.a15 = 1;\n  this.a16 = 1;\n  this.a17 = 1;\n  this.a18 = 1;\n  this.a19 = 1;\n};\nfunction B() {\n  A.call(this);\n  this.b = 1;\n};\n".as_ptr());
        let func = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::GetGlobal_JSFunction(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"B".as_ptr(),
        );
        // Zero instances have been created so far.
        rt::check!(
            !JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!func->has_initial_map()"
        );
        let new_script =
            InObjectSlackTrackingTest::v8_compile(this as *mut InObjectSlackTrackingTest, c"new B()".as_ptr());
        InObjectSlackTrackingTest::RunI_JSObject(this as *mut InObjectSlackTrackingTest, new_script);
        rt::check!(
            JSFunction::has_initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"func->has_initial_map()"
        );
        let initial_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::initial_map(func.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            instance_types::JS_OBJECT_TYPE,
            Map::instance_type(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == initial_map->instance_type()");
        // One instance of a subclass created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 1,
            Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 1 == initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        // Create two instances in order to ensure that |obj|.o is a data field
        // in case of Function subclassing.
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(InObjectSlackTrackingTest::RunI_JSObject(
            this as *mut InObjectSlackTrackingTest,
            new_script,
        ));
        // Two instances of a subclass created.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            Map::kSlackTrackingCounterStart - 2,
            Map::construction_counter(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"Map::kSlackTrackingCounterStart - 2 == initial_map->construction_counter()");
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"initial_map->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            InObjectSlackTrackingTest::IsObjectShrinkable(
                this as *mut InObjectSlackTrackingTest,
                obj.internal_op_deref_const_6bcd5()
            ),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        // Create several subclass instances to complete the tracking.
        for _ in 2..Map::kGenerousAllocationCount {
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
                c"initial_map->IsInobjectSlackTrackingInProgress()"
            );
            let tmp = DirectHandle::<JSObject>::internal_new_T_674_f08ef(InObjectSlackTrackingTest::RunI_JSObject(
                this as *mut InObjectSlackTrackingTest,
                new_script,
            ));
            let _cmp = CmpEQImpl_bool_bool(
                Map::IsInobjectSlackTrackingInProgress(
                    initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
                InObjectSlackTrackingTest::IsObjectShrinkable(
                    this as *mut InObjectSlackTrackingTest,
                    tmp.internal_op_deref_const_6bcd5(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"initial_map->IsInobjectSlackTrackingInProgress() == IsObjectShrinkable(*tmp)");
        }
        rt::check!(
            !Map::IsInobjectSlackTrackingInProgress(initial_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!initial_map->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            !InObjectSlackTrackingTest::IsObjectShrinkable(
                this as *mut InObjectSlackTrackingTest,
                obj.internal_op_deref_const_6bcd5()
            ),
            V8_Fatal,
            c"!IsObjectShrinkable(*obj)"
        );
        // No slack left.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            21,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"21 == obj->map()->GetInObjectProperties()");
        let _cmp = base_CmpEQImpl_T_T_424_eb435(
            instance_types::JS_OBJECT_TYPE,
            Map::instance_type(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"JS_OBJECT_TYPE == obj->map()->instance_type()");
    }
}

pub static InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test_test_info_() {
    *InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1444_41444);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SubclassTranspiledClassHierarchy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1157,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1157,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1157,
            ),
            __Cr_unique_ptr_1444_41444::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test,
                >::internal_new_18c7e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_SubclassTranspiledClassHierarchy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test_vtable {
        destroy: InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // For classes without any this.prop assignments in their
        // constructors we start out with 10 inobject properties.
        let mut obj = InObjectSlackTrackingTest::CompileRunI_JSObject(
            this as *mut InObjectSlackTrackingTest,
            c"new (class {});\n".as_ptr(),
        );
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow()
            ),
            V8_Fatal,
            c"obj->map()->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            InObjectSlackTrackingTest::IsObjectShrinkable(
                this as *mut InObjectSlackTrackingTest,
                obj.internal_op_deref_const_6bcd5()
            ),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            10,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"10 == obj->map()->GetInObjectProperties()");
        // For classes with N explicit this.prop assignments in their
        // constructors we start out with N+8 inobject properties.
        obj = InObjectSlackTrackingTest::CompileRunI_JSObject(
            this as *mut InObjectSlackTrackingTest,
            c"new (class {\n  constructor() {\n    this.x = 1;\n    this.y = 2;\n    this.z = 3;\n  }\n});\n".as_ptr(),
        );
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow()
            ),
            V8_Fatal,
            c"obj->map()->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            InObjectSlackTrackingTest::IsObjectShrinkable(
                this as *mut InObjectSlackTrackingTest,
                obj.internal_op_deref_const_6bcd5()
            ),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3 + 8,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test_test_info_() {
    *InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12d7);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress8853_ClassConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1231,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1231,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1231,
            ),
            unique_ptr_12d7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test,
                >::internal_new_a041a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_Regress8853_ClassConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test_vtable {
        destroy: InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // For class hierarchies without any this.prop assignments in their
        // constructors we reserve 2 inobject properties per constructor plus
        // 8 inobject properties slack on top.
        rt::local!(base, string);
        string::ctor_0(base, c"(class {})".as_ptr(), rt::zeroed!(allocator<i8>));
        let _base = rt::guard(base);
        for i in 1..10i32 {
            let mut script = rt::room!(string);
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"new ".as_ptr(), base);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut script,
                    t_1.live(),
                    c";\n".as_ptr(),
                );
            }
            let _script = rt::guard(&raw mut script);
            let obj = InObjectSlackTrackingTest::CompileRunI_JSObject(
                this as *mut InObjectSlackTrackingTest,
                string::__Cr_c_str_const_e0295(&raw const script),
            );
            rt::check!(
                Map::IsInobjectSlackTrackingInProgress(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow()
                ),
                V8_Fatal,
                c"obj->map()->IsInobjectSlackTrackingInProgress()"
            );
            rt::check!(
                InObjectSlackTrackingTest::IsObjectShrinkable(
                    this as *mut InObjectSlackTrackingTest,
                    obj.internal_op_deref_const_6bcd5()
                ),
                V8_Fatal,
                c"IsObjectShrinkable(*obj)"
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                8i32.wrapping_add(2i32.wrapping_mul(i)),
                Map::GetInObjectProperties(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"8 + 2 * i == obj->map()->GetInObjectProperties()");
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"(class extends ".as_ptr(), base);
                        t_3.live()
                    },
                    c" {})".as_ptr(),
                );
                string::__Cr_op_assign_string_ref_7549b(base, t_2.live());
            }
        }
    }
}

pub static InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test_test_info_() {
    *InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c0aa_2c0aa);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress8853_ClassHierarchy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1254,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1254,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1254,
            ),
            __Cr_unique_ptr_c0aa_2c0aa::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test,
                >::internal_new_efcdc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_Regress8853_ClassHierarchy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test_vtable {
        destroy: InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // For constructor functions without any this.prop assignments in
        // them we start out with 10 inobject properties.
        let mut obj = InObjectSlackTrackingTest::CompileRunI_JSObject(
            this as *mut InObjectSlackTrackingTest,
            c"new (function() {});\n".as_ptr(),
        );
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow()
            ),
            V8_Fatal,
            c"obj->map()->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            InObjectSlackTrackingTest::IsObjectShrinkable(
                this as *mut InObjectSlackTrackingTest,
                obj.internal_op_deref_const_6bcd5()
            ),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            10,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"10 == obj->map()->GetInObjectProperties()");
        // For constructor functions with N explicit this.prop assignments
        // in them we start out with N+8 inobject properties.
        obj = InObjectSlackTrackingTest::CompileRunI_JSObject(this as *mut InObjectSlackTrackingTest, c"new (function() {\n  this.a = 1;\n  this.b = 2;\n  this.c = 3;\n  this.d = 3;\n  this.c = 3;\n  this.f = 3;\n});\n".as_ptr());
        rt::check!(
            Map::IsInobjectSlackTrackingInProgress(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow()
            ),
            V8_Fatal,
            c"obj->map()->IsInobjectSlackTrackingInProgress()"
        );
        rt::check!(
            InObjectSlackTrackingTest::IsObjectShrinkable(
                this as *mut InObjectSlackTrackingTest,
                obj.internal_op_deref_const_6bcd5()
            ),
            V8_Fatal,
            c"IsObjectShrinkable(*obj)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            6 + 8,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"6 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test_test_info_() {
    *InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e507);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress8853_FunctionConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1269,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1269,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1269,
            ),
            unique_ptr_e507::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test,
                >::internal_new_49e0b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_Regress8853_FunctionConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test_vtable {
        destroy: InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = InObjectSlackTrackingTest::CompileRunI_JSObject(this as *mut InObjectSlackTrackingTest, c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n});\n".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            11 + 8,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"11 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test_test_info_() {
    *InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae31);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstanceFieldsArePropertiesDefaultConstructorLazy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1294,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1294,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1294,
            ),
            unique_ptr_ae31::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test,
                >::internal_new_0784c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorLazy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test_vtable {
        destroy: InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let obj = InObjectSlackTrackingTest::CompileRunI_JSObject(this as *mut InObjectSlackTrackingTest, c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n  constructor() {\n    this.x11 = null;\n    this.x12 = null;\n    this.x12 = null;\n    this.x14 = null;\n    this.x15 = null;\n    this.x16 = null;\n    this.x17 = null;\n    this.x18 = null;\n    this.x19 = null;\n    this.x20 = null;\n  }\n});\n".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            21 + 8,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"21 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test_test_info_() {
    *InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d92);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstanceFieldsArePropertiesFieldsAndConstructorLazy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1313,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1313,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1313,
            ),
            unique_ptr_0d92::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test,
                >::internal_new_fcbbf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorLazy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test_vtable {
        destroy: InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_lazy, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_lazy, &raw mut (*v8_flags.p()).lazy, false);
        let _no_lazy = rt::guard(no_lazy);
        let obj = InObjectSlackTrackingTest::CompileRunI_JSObject(this as *mut InObjectSlackTrackingTest, c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n});\n".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            11 + 8,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"11 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test_test_info_() {
    *InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f37);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstanceFieldsArePropertiesDefaultConstructorEager".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1344,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1344,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1344,
            ),
            unique_ptr_4f37::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test>,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test,
                >::internal_new_36209());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_InstanceFieldsArePropertiesDefaultConstructorEager_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test {
    pub base: InObjectSlackTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test_vtable {
    pub destroy: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test),
    pub delete: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test),
    pub SetUp: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test),
    pub TearDown: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test),
    pub TestBody: unsafe fn(*mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test),
    pub Setup: unsafe fn(
        *mut InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test_VTABLE: rt::Const<(
    rt::VTable<InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test_vtable {
        destroy: InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test::dtor,
        delete: |p0| unsafe {
            InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InObjectSlackTrackingTest::ctor(this as *mut InObjectSlackTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(no_lazy, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(no_lazy, &raw mut (*v8_flags.p()).lazy, false);
        let _no_lazy = rt::guard(no_lazy);
        let obj = InObjectSlackTrackingTest::CompileRunI_JSObject(this as *mut InObjectSlackTrackingTest, c"new (class {\n  x00 = null;\n  x01 = null;\n  x02 = null;\n  x03 = null;\n  x04 = null;\n  x05 = null;\n  x06 = null;\n  x07 = null;\n  x08 = null;\n  x09 = null;\n  x10 = null;\n  constructor() {\n    this.x11 = null;\n    this.x12 = null;\n    this.x12 = null;\n    this.x14 = null;\n    this.x15 = null;\n    this.x16 = null;\n    this.x17 = null;\n    this.x18 = null;\n    this.x19 = null;\n    this.x20 = null;\n  }\n});\n".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            21 + 8,
            Map::GetInObjectProperties(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"21 + 8 == obj->map()->GetInObjectProperties()");
    }
}

pub static InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test_test_info_() {
    *InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f358);
        string::ctor_0(t_1.p(), c"InObjectSlackTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstanceFieldsArePropertiesFieldsAndConstructorEager".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1365,
                );
                t_2.live()
            },
            GetTypeId_InObjectSlackTrackingTest(),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1365,
            ),
            SuiteApiResolver::<InObjectSlackTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/inobject-slack-tracking-unittest.cc".as_ptr(),
                1365,
            ),
            unique_ptr_f358::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test,
                    >,
                >(TestFactoryImpl::<
                    InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test,
                >::internal_new_9ea57());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InObjectSlackTrackingTest_InstanceFieldsArePropertiesFieldsAndConstructorEager_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InObjectSlackTrackingTest::dtor(this as *mut InObjectSlackTrackingTest); }
}
