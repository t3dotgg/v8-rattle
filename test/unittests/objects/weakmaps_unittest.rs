// Copyright 2011 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/objects/weakmaps-unittest.cc

use crate::instance_types;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_72fc, unique_ptr_741e, unique_ptr_775e, unique_ptr_8b5e, unique_ptr_93b2,
    unique_ptr_9f57, unique_ptr_f238, unique_ptr_ff49,
};
use crate::lib::__utility::pair::{pair_Handle_Object_ptr_i32, pair_Persistent_Value_ptr_i32};
use crate::lib::string::basic_string;
use crate::opaque::GCEpochTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_i32_T_443_64a3b};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{allocation_type, new_js_object_type};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, kElementsStartIndex, kEntrySize,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithHeapInternalsAndContext;
use crate::test_::unittests::heap::heap_utils::{HeapInternalsBase, ManualGCScope, TestWithHeapInternals};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static NumberOfWeakCalls: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn WeakPointerCallback(data: *const WeakCallbackInfo<(), rt::c_void>) {
    let p = WeakCallbackInfo::<(), rt::c_void>::GetParameter(data) as *mut pair_Persistent_Value_ptr_i32;
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1234, (*p).second);
    rt::check!(_cmp, V8_Fatal, c"1234 == p->second");
    *NumberOfWeakCalls.p() = (*NumberOfWeakCalls.p()).wrapping_add(1);
    PersistentBase::<Value>::Reset((*p).first as *mut PersistentBase<Value>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Weakness_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Weakness_Test_vtable {
    pub destroy: unsafe fn(*mut WeakMapsTest_Weakness_Test),
    pub delete: unsafe fn(*mut WeakMapsTest_Weakness_Test),
    pub SetUp: unsafe fn(*mut WeakMapsTest_Weakness_Test),
    pub TearDown: unsafe fn(*mut WeakMapsTest_Weakness_Test),
    pub TestBody: unsafe fn(*mut WeakMapsTest_Weakness_Test),
    pub Setup: unsafe fn(*mut WeakMapsTest_Weakness_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakMapsTest_Weakness_Test_VTABLE: rt::Const<(rt::VTable<WeakMapsTest_Weakness_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTest_Weakness_Test_vtable {
            destroy: WeakMapsTest_Weakness_Test::dtor,
            delete: |p0| unsafe {
                WeakMapsTest_Weakness_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WeakMapsTest_Weakness_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WeakMapsTest_Weakness_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).incremental_marking, false);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let weakmap = Factory::NewJSWeakMap(Isolate::factory(isolate));
        let global_handles = Isolate::global_handles(isolate);
        // Keep global reference to the key.
        let mut key: Handle<Object> = {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                factory,
                instance_types::JS_OBJECT_TYPE,
                JSObject::kHeaderSize,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
            let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
                factory,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            Handle::<Object>::new_T_172::<JSObject>(GlobalHandles::internal_Create_T_19_50ebd::<JSObject>(
                global_handles,
                object.internal_op_deref_const_6bcd5(),
            ))
        };
        rt::check!(!GlobalHandles::IsWeak(key.base.location()), V8_Fatal, c"!global_handles->IsWeak(key.location())");
        // Put two chained entries into weak map.
        {
            let _inner_scope_2 = rt::scoped(HandleScope::new(isolate));
            let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                factory,
                instance_types::JS_OBJECT_TYPE,
                JSObject::kHeaderSize,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
            let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
                factory,
                map,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(23), isolate);
            let hash = Object::GetOrCreateHash(key.internal_op_deref_const_2e33d(), isolate).value();
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::internal_new_T_674_84c5b::<JSWeakMap>(weakmap),
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                DirectHandle::<Object>::new_T_669::<JSObject>(object),
                hash,
            );
            let object_hash = Object::GetOrCreateHash(
                Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base),
                isolate,
            )
            .value();
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::internal_new_T_674_84c5b::<JSWeakMap>(weakmap),
                DirectHandle::<Object>::new_T_669::<JSObject>(object),
                DirectHandle::<Object>::new_T_669::<Smi>(smi),
                object_hash,
            );
        }
        // Put a symbol key into weak map.
        {
            let _inner_scope_3 = rt::scoped(HandleScope::new(isolate));
            let symbol =
                DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
            let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(23), isolate);
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::internal_new_T_674_84c5b::<JSWeakMap>(weakmap),
                DirectHandle::<Object>::new_T_669::<Symbol>(symbol),
                DirectHandle::<Object>::new_T_669::<Smi>(smi),
                Name::hash(symbol.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Name) as i32,
            );
        }
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            3,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        // Force a full GC.
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, Isolate::heap(isolate));
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *NumberOfWeakCalls.p());
        rt::check!(_cmp, V8_Fatal, c"0 == NumberOfWeakCalls");
        // Symbol key should be deleted.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            2,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfDeletedElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfDeletedElements()");
        // Make the global reference to the key weak.
        let mut handle_and_id = pair_Handle_Object_ptr_i32::__Cr_new_T_T_155_a811d(&raw mut key, 1234);
        GlobalHandles::MakeWeak_usize_ptr(
            key.base.location(),
            &raw mut handle_and_id as *mut rt::c_void,
            Some(WeakPointerCallback),
            weak_callback_type::kParameter,
        );
        rt::check!(GlobalHandles::IsWeak(key.base.location()), V8_Fatal, c"global_handles->IsWeak(key.location())");
        {
            // We need to invoke GC without stack, otherwise some objects may not be
            // reclaimed because of conservative stack scanning.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, Isolate::heap(isolate));
            let _no_stack_scanning_2 = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *NumberOfWeakCalls.p());
        rt::check!(_cmp, V8_Fatal, c"1 == NumberOfWeakCalls");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            0,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            3,
            HashTableBase::NumberOfDeletedElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfDeletedElements()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const WeakMapsTest_Weakness_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakMapsTest_Weakness_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakMapsTest_Weakness_Test_test_info_() {
    *WeakMapsTest_Weakness_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_741e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Weakness".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 58);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 58), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 58), unique_ptr_741e::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakMapsTest_Weakness_Test>>(TestFactoryImpl::<WeakMapsTest_Weakness_Test>::internal_new_10f00());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTest_Weakness_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Shrinking_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Shrinking_Test_vtable {
    pub destroy: unsafe fn(*mut WeakMapsTest_Shrinking_Test),
    pub delete: unsafe fn(*mut WeakMapsTest_Shrinking_Test),
    pub SetUp: unsafe fn(*mut WeakMapsTest_Shrinking_Test),
    pub TearDown: unsafe fn(*mut WeakMapsTest_Shrinking_Test),
    pub TestBody: unsafe fn(*mut WeakMapsTest_Shrinking_Test),
    pub Setup: unsafe fn(*mut WeakMapsTest_Shrinking_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakMapsTest_Shrinking_Test_VTABLE: rt::Const<(rt::VTable<WeakMapsTest_Shrinking_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTest_Shrinking_Test_vtable {
            destroy: WeakMapsTest_Shrinking_Test::dtor,
            delete: |p0| unsafe {
                WeakMapsTest_Shrinking_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WeakMapsTest_Shrinking_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WeakMapsTest_Shrinking_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, Isolate::heap(isolate));
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let weakmap =
            DirectHandle::<JSWeakMap>::internal_new_T_674_f08ef(Factory::NewJSWeakMap(Isolate::factory(isolate)));
        // Check initial capacity.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            32,
            HashTableBase::Capacity(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == Cast<EphemeronHashTable>(weakmap->table())->Capacity()");
        // Fill up weak map to trigger capacity change.
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
                factory,
                instance_types::JS_OBJECT_TYPE,
                JSObject::kHeaderSize,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                allocation_type::kMap,
            ));
            for i in 0..32i32 {
                let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
                    factory,
                    map,
                    allocation_type::kYoung,
                    MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ));
                let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
                let object_hash = Object::GetOrCreateHash(
                    Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base),
                    isolate,
                )
                .value();
                JSWeakCollection::Set(
                    DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakMap>(weakmap),
                    DirectHandle::<Object>::new_T_669::<JSObject>(object),
                    DirectHandle::<Object>::new_T_669::<Smi>(smi),
                    object_hash,
                );
            }
        }
        // Check increased capacity.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            128,
            HashTableBase::Capacity(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"128 == Cast<EphemeronHashTable>(weakmap->table())->Capacity()");
        // Force a full GC.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            32,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            0,
            HashTableBase::NumberOfDeletedElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfDeletedElements()");
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            0,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfElements()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            32,
            HashTableBase::NumberOfDeletedElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == Cast<EphemeronHashTable>(weakmap->table())->NumberOfDeletedElements()");
        // Check shrunk capacity.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            32,
            HashTableBase::Capacity(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == Cast<EphemeronHashTable>(weakmap->table())->Capacity()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const WeakMapsTest_Shrinking_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakMapsTest_Shrinking_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakMapsTest_Shrinking_Test_test_info_() {
    *WeakMapsTest_Shrinking_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Shrinking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 132);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 132), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 132), unique_ptr_9f57::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakMapsTest_Shrinking_Test>>(TestFactoryImpl::<WeakMapsTest_Shrinking_Test>::internal_new_bc30a());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTest_Shrinking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

pub unsafe fn EphemeronHashTableContainsKey(
    table: internal_Tagged_c3d49<EphemeronHashTable>,
    key: Tagged_HeapObject,
) -> bool {
    let mut range_1 = HashTableBase::IterateEntries(table.op_arrow() as *const HashTableBase);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        if HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_KeyAt_InternalIndex_11b59::<
            { kEntrySize },
            { kElementsStartIndex },
        >(table.op_arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>, i)
        .base
        .op_eq::<1>(key.base)
        {
            return true;
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_WeakMapPromotionMarkCompact_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_WeakMapPromotionMarkCompact_Test_vtable {
    pub destroy: unsafe fn(*mut WeakMapsTest_WeakMapPromotionMarkCompact_Test),
    pub delete: unsafe fn(*mut WeakMapsTest_WeakMapPromotionMarkCompact_Test),
    pub SetUp: unsafe fn(*mut WeakMapsTest_WeakMapPromotionMarkCompact_Test),
    pub TearDown: unsafe fn(*mut WeakMapsTest_WeakMapPromotionMarkCompact_Test),
    pub TestBody: unsafe fn(*mut WeakMapsTest_WeakMapPromotionMarkCompact_Test),
    pub Setup: unsafe fn(*mut WeakMapsTest_WeakMapPromotionMarkCompact_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakMapsTest_WeakMapPromotionMarkCompact_Test_VTABLE: rt::Const<(
    rt::VTable<WeakMapsTest_WeakMapPromotionMarkCompact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapsTest_WeakMapPromotionMarkCompact_Test_vtable {
        destroy: WeakMapsTest_WeakMapPromotionMarkCompact_Test::dtor,
        delete: |p0| unsafe {
            WeakMapsTest_WeakMapPromotionMarkCompact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakMapsTest_WeakMapPromotionMarkCompact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakMapsTest_WeakMapPromotionMarkCompact_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let weakmap =
            DirectHandle::<JSWeakMap>::internal_new_T_674_f08ef(Factory::NewJSWeakMap(Isolate::factory(isolate)));
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !HeapLayout::InYoungGeneration(JSWeakCollection::table(
                weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
            )),
            V8_Fatal,
            c"!HeapLayout::InYoungGeneration(weakmap->table())"
        );
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
            factory,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let object_hash = Object::GetOrCreateHash(
            Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base),
            isolate,
        )
        .value();
        JSWeakCollection::Set(
            DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakMap>(weakmap),
            DirectHandle::<Object>::new_T_669::<JSObject>(object),
            DirectHandle::<Object>::new_T_669::<Smi>(smi),
            object_hash,
        );
        rt::check!(
            EphemeronHashTableContainsKey(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug()
                ),
                object.internal_op_deref_const_6bcd5().base
            ),
            V8_Fatal,
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !HeapLayout::InYoungGeneration_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InYoungGeneration(*object)"
        );
        rt::check!(
            !HeapLayout::InYoungGeneration(JSWeakCollection::table(
                weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
            )),
            V8_Fatal,
            c"!HeapLayout::InYoungGeneration(weakmap->table())"
        );
        rt::check!(
            EphemeronHashTableContainsKey(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug()
                ),
                object.internal_op_deref_const_6bcd5().base
            ),
            V8_Fatal,
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !HeapLayout::InYoungGeneration_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InYoungGeneration(*object)"
        );
        rt::check!(
            !HeapLayout::InYoungGeneration(JSWeakCollection::table(
                weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
            )),
            V8_Fatal,
            c"!HeapLayout::InYoungGeneration(weakmap->table())"
        );
        rt::check!(
            EphemeronHashTableContainsKey(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug()
                ),
                object.internal_op_deref_const_6bcd5().base
            ),
            V8_Fatal,
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const WeakMapsTest_WeakMapPromotionMarkCompact_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakMapsTest_WeakMapPromotionMarkCompact_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakMapsTest_WeakMapPromotionMarkCompact_Test_test_info_() {
    *WeakMapsTest_WeakMapPromotionMarkCompact_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b5e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"WeakMapPromotionMarkCompact".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 183);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 183), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 183), unique_ptr_8b5e::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakMapsTest_WeakMapPromotionMarkCompact_Test>>(TestFactoryImpl::<WeakMapsTest_WeakMapPromotionMarkCompact_Test>::internal_new_63f02eadd979c63d());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTest_WeakMapPromotionMarkCompact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_WeakMapScavenge_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_WeakMapScavenge_Test_vtable {
    pub destroy: unsafe fn(*mut WeakMapsTest_WeakMapScavenge_Test),
    pub delete: unsafe fn(*mut WeakMapsTest_WeakMapScavenge_Test),
    pub SetUp: unsafe fn(*mut WeakMapsTest_WeakMapScavenge_Test),
    pub TearDown: unsafe fn(*mut WeakMapsTest_WeakMapScavenge_Test),
    pub TestBody: unsafe fn(*mut WeakMapsTest_WeakMapScavenge_Test),
    pub Setup: unsafe fn(*mut WeakMapsTest_WeakMapScavenge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakMapsTest_WeakMapScavenge_Test_VTABLE: rt::Const<
    (rt::VTable<WeakMapsTest_WeakMapScavenge_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapsTest_WeakMapScavenge_Test_vtable {
        destroy: WeakMapsTest_WeakMapScavenge_Test::dtor,
        delete: |p0| unsafe {
            WeakMapsTest_WeakMapScavenge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakMapsTest_WeakMapScavenge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakMapsTest_WeakMapScavenge_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if FlagValues::single_generation.to_bool() {
            return;
        }
        if (*v8_flags.p()).stress_incremental_marking.to_bool() {
            return;
        }
        if (*v8_flags.p()).scavenger_chaos_mode.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).scavenger_precise_object_pinning, false);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let weakmap = Factory::NewJSWeakMap(Isolate::factory(isolate));
        TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            HeapLayout::InYoungGeneration(JSWeakCollection::table(
                weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
            )),
            V8_Fatal,
            c"HeapLayout::InYoungGeneration(weakmap->table())"
        );
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_OBJECT_TYPE,
            JSObject::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        let object = Factory::NewJSObjectFromMap(
            factory,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let object_hash = Object::GetOrCreateHash(
            Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_a21ff().base.base),
            isolate,
        )
        .value();
        JSWeakCollection::Set(
            DirectHandle::<JSWeakCollection>::internal_new_T_674_84c5b::<JSWeakMap>(weakmap),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(object),
            DirectHandle::<Object>::new_T_669::<Smi>(smi),
            object_hash,
        );
        rt::check!(
            EphemeronHashTableContainsKey(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug()
                ),
                object.internal_op_deref_const_a21ff().base
            ),
            V8_Fatal,
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
        if !(*v8_flags.p()).minor_ms.to_bool() {
            // CSS prevents promoting objects to the old generation.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, Isolate::heap(isolate));
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            TestWithHeapInternals::InvokeAtomicMinorGC(this as *mut TestWithHeapInternals);
            rt::check!(
                HeapLayout::InYoungGeneration_Tagged_HeapObject(object.internal_op_deref_const_a21ff().base),
                V8_Fatal,
                c"HeapLayout::InYoungGeneration(*object)"
            );
            rt::check!(
                !HeapLayout::InYoungGeneration(JSWeakCollection::table(
                    weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                )),
                V8_Fatal,
                c"!HeapLayout::InYoungGeneration(weakmap->table())"
            );
            rt::check!(
                EphemeronHashTableContainsKey(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                        JSWeakCollection::table(
                            weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                        ),
                        SourceLocation::CurrentIfDebug()
                    ),
                    object.internal_op_deref_const_a21ff().base
                ),
                V8_Fatal,
                c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
            );
        }
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(
            !HeapLayout::InYoungGeneration_Tagged_HeapObject(object.internal_op_deref_const_a21ff().base),
            V8_Fatal,
            c"!HeapLayout::InYoungGeneration(*object)"
        );
        rt::check!(
            !HeapLayout::InYoungGeneration(JSWeakCollection::table(
                weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
            )),
            V8_Fatal,
            c"!HeapLayout::InYoungGeneration(weakmap->table())"
        );
        rt::check!(
            EphemeronHashTableContainsKey(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakmap.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug()
                ),
                object.internal_op_deref_const_a21ff().base
            ),
            V8_Fatal,
            c"EphemeronHashTableContainsKey( Cast<EphemeronHashTable>(weakmap->table()), *object)"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const WeakMapsTest_WeakMapScavenge_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakMapsTest_WeakMapScavenge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakMapsTest_WeakMapScavenge_Test_test_info_() {
    *WeakMapsTest_WeakMapScavenge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_72fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"WeakMapScavenge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 217);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 217), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 217), unique_ptr_72fc::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakMapsTest_WeakMapScavenge_Test>>(TestFactoryImpl::<WeakMapsTest_WeakMapScavenge_Test>::internal_new_ed6dc());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTest_WeakMapScavenge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

/// Test that weak map values on an evacuation candidate which are not reachable
/// by other paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Regress2060a_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Regress2060a_Test_vtable {
    pub destroy: unsafe fn(*mut WeakMapsTest_Regress2060a_Test),
    pub delete: unsafe fn(*mut WeakMapsTest_Regress2060a_Test),
    pub SetUp: unsafe fn(*mut WeakMapsTest_Regress2060a_Test),
    pub TearDown: unsafe fn(*mut WeakMapsTest_Regress2060a_Test),
    pub TestBody: unsafe fn(*mut WeakMapsTest_Regress2060a_Test),
    pub Setup: unsafe fn(*mut WeakMapsTest_Regress2060a_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakMapsTest_Regress2060a_Test_VTABLE: rt::Const<(rt::VTable<WeakMapsTest_Regress2060a_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTest_Regress2060a_Test_vtable {
            destroy: WeakMapsTest_Regress2060a_Test::dtor,
            delete: |p0| unsafe {
                WeakMapsTest_Regress2060a_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WeakMapsTest_Regress2060a_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WeakMapsTest_Regress2060a_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).compact_on_every_full_gc, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false); // For SimulateFullSpace.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let factory = Isolate::factory(isolate);
        let heap = Isolate::heap(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_function_string_db112(factory as *mut FactoryBase<Factory>),
            ),
        ));
        let key = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            function,
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weakmap =
            DirectHandle::<JSWeakMap>::internal_new_T_674_f08ef(Factory::NewJSWeakMap(Isolate::factory(isolate)));
        // Start second old-space page so that values land on evacuation candidate.
        let this_1 = Heap::old_space(heap) as *mut PagedSpaceBase;
        let first_page: *mut NormalPage = PagedSpaceBase::first_page(this_1);
        TestWithHeapInternals::SimulateFullSpace(Heap::old_space(heap) as *mut PagedSpace);
        // Fill up weak map with values on an evacuation candidate.
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            for _ in 0..32i32 {
                let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
                    factory,
                    function,
                    allocation_type::kOld,
                    new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                ));
                rt::check!(
                    !HeapLayout::InYoungGeneration_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base),
                    V8_Fatal,
                    c"!HeapLayout::InYoungGeneration(*object)"
                );
                rt::check!(
                    !BasePage::Contains(
                        first_page as *const BasePage,
                        HeapObject::address(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        )
                    ),
                    V8_Fatal,
                    c"!first_page->Contains(object->address())"
                );
                let hash = Object::GetOrCreateHash(
                    Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
                    isolate,
                )
                .value();
                JSWeakCollection::Set(
                    DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakMap>(weakmap),
                    DirectHandle::<Object>::new_T_669::<JSObject>(key),
                    DirectHandle::<Object>::new_T_669::<JSObject>(object),
                    hash,
                );
            }
        }
        // Force compacting garbage collection.
        rt::check!((*v8_flags.p()).compact_on_every_full_gc.to_bool(), V8_Fatal, c"v8_flags.compact_on_every_full_gc");
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const WeakMapsTest_Regress2060a_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that weak map values on an evacuation candidate which are not reachable
        // by other paths are correctly recorded in the slots buffer.
    }
}

pub static WeakMapsTest_Regress2060a_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakMapsTest_Regress2060a_Test_test_info_() {
    *WeakMapsTest_Regress2060a_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_93b2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Regress2060a".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 261);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 261), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 261), unique_ptr_93b2::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakMapsTest_Regress2060a_Test>>(TestFactoryImpl::<WeakMapsTest_Regress2060a_Test>::internal_new_6763a());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTest_Regress2060a_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

/// Test that weak map keys on an evacuation candidate which are reachable by
/// other strong paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Regress2060b_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Regress2060b_Test_vtable {
    pub destroy: unsafe fn(*mut WeakMapsTest_Regress2060b_Test),
    pub delete: unsafe fn(*mut WeakMapsTest_Regress2060b_Test),
    pub SetUp: unsafe fn(*mut WeakMapsTest_Regress2060b_Test),
    pub TearDown: unsafe fn(*mut WeakMapsTest_Regress2060b_Test),
    pub TestBody: unsafe fn(*mut WeakMapsTest_Regress2060b_Test),
    pub Setup: unsafe fn(*mut WeakMapsTest_Regress2060b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakMapsTest_Regress2060b_Test_VTABLE: rt::Const<(rt::VTable<WeakMapsTest_Regress2060b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTest_Regress2060b_Test_vtable {
            destroy: WeakMapsTest_Regress2060b_Test::dtor,
            delete: |p0| unsafe {
                WeakMapsTest_Regress2060b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WeakMapsTest_Regress2060b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WeakMapsTest_Regress2060b_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).compact_on_every_full_gc, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false); // For SimulateFullSpace.
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(manual_gc_scope, isolate);
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let factory = Isolate::factory(isolate);
        let heap = Isolate::heap(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_function_string_db112(factory as *mut FactoryBase<Factory>),
            ),
        ));
        // Start second old-space page so that keys land on evacuation candidate.
        let this_1 = Heap::old_space(heap) as *mut PagedSpaceBase;
        let first_page: *mut NormalPage = PagedSpaceBase::first_page(this_1);
        TestWithHeapInternals::SimulateFullSpace(Heap::old_space(heap) as *mut PagedSpace);
        // Fill up weak map with keys on an evacuation candidate.
        rt::local!(keys, [Handle<JSObject>; 32]);
        rt::construct_array(keys as *mut Handle<JSObject>, rt::len(keys), |e_2| *e_2 = Handle::<JSObject>::new());
        for i in 0..32i32 {
            *(keys as *mut Handle<JSObject>).offset(i as isize) = Factory::NewJSObject(
                factory,
                function,
                allocation_type::kOld,
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            rt::check!(
                !HeapLayout::InYoungGeneration_Tagged_HeapObject(
                    (*(keys as *mut Handle<JSObject>).offset(i as isize)).internal_op_deref_const_a21ff().base
                ),
                V8_Fatal,
                c"!HeapLayout::InYoungGeneration(*keys[i])"
            );
            rt::check!(
                !BasePage::Contains(
                    first_page as *const BasePage,
                    HeapObject::address(
                        (*(keys as *mut Handle<JSObject>).offset(i as isize)).internal_op_arrow_const_e867b().op_arrow()
                            as *const HeapObject
                    )
                ),
                V8_Fatal,
                c"!first_page->Contains(keys[i]->address())"
            );
        }
        let weakmap =
            DirectHandle::<JSWeakMap>::internal_new_T_674_f08ef(Factory::NewJSWeakMap(Isolate::factory(isolate)));
        for i in 0..32i32 {
            let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            let hash = Object::GetOrCreateHash(
                Tagged_Object::new_TaggedImpl_1_usize(
                    (*(keys as *mut Handle<JSObject>).offset(i as isize)).internal_op_deref_const_a21ff().base.base,
                ),
                isolate,
            )
            .value();
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakMap>(weakmap),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(
                    *(keys as *mut Handle<JSObject>).offset(i as isize),
                ),
                DirectHandle::<Object>::new_T_669::<Smi>(smi),
                hash,
            );
        }
        // Force compacting garbage collection. The subsequent collections are used
        // to verify that key references were actually updated.
        rt::check!((*v8_flags.p()).compact_on_every_full_gc.to_bool(), V8_Fatal, c"v8_flags.compact_on_every_full_gc");
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const WeakMapsTest_Regress2060b_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that weak map keys on an evacuation candidate which are reachable by
        // other strong paths are correctly recorded in the slots buffer.
    }
}

pub static WeakMapsTest_Regress2060b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakMapsTest_Regress2060b_Test_test_info_() {
    *WeakMapsTest_Regress2060b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff49);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Regress2060b".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 299);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 299), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 299), unique_ptr_ff49::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakMapsTest_Regress2060b_Test>>(TestFactoryImpl::<WeakMapsTest_Regress2060b_Test>::internal_new_cbfb0());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTest_Regress2060b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Regress399527_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_Regress399527_Test_vtable {
    pub destroy: unsafe fn(*mut WeakMapsTest_Regress399527_Test),
    pub delete: unsafe fn(*mut WeakMapsTest_Regress399527_Test),
    pub SetUp: unsafe fn(*mut WeakMapsTest_Regress399527_Test),
    pub TearDown: unsafe fn(*mut WeakMapsTest_Regress399527_Test),
    pub TestBody: unsafe fn(*mut WeakMapsTest_Regress399527_Test),
    pub Setup: unsafe fn(*mut WeakMapsTest_Regress399527_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakMapsTest_Regress399527_Test_VTABLE: rt::Const<(rt::VTable<WeakMapsTest_Regress399527_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WeakMapsTest_Regress399527_Test_vtable {
            destroy: WeakMapsTest_Regress399527_Test::dtor,
            delete: |p0| unsafe {
                WeakMapsTest_Regress399527_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WeakMapsTest_Regress399527_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WeakMapsTest_Regress399527_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        ));
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let heap = Isolate::heap(isolate);
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            Factory::NewJSWeakMap(Isolate::factory(isolate));
            HeapInternalsBase::SimulateIncrementalMarking(this as *mut HeapInternalsBase, heap, true);
        }
        // The weak map is marked black here but leaving the handle scope will make
        // the object unreachable. Aborting incremental marking will clear all the
        // marking bits which makes the weak map garbage.
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const WeakMapsTest_Regress399527_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakMapsTest_Regress399527_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakMapsTest_Regress399527_Test_test_info_() {
    *WeakMapsTest_Regress399527_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f238);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"Regress399527".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 341);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 341), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 341), unique_ptr_f238::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakMapsTest_Regress399527_Test>>(TestFactoryImpl::<WeakMapsTest_Regress399527_Test>::internal_new_b8374());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTest_Regress399527_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_WeakMapsWithChainedEntries_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakMapsTest_WeakMapsWithChainedEntries_Test_vtable {
    pub destroy: unsafe fn(*mut WeakMapsTest_WeakMapsWithChainedEntries_Test),
    pub delete: unsafe fn(*mut WeakMapsTest_WeakMapsWithChainedEntries_Test),
    pub SetUp: unsafe fn(*mut WeakMapsTest_WeakMapsWithChainedEntries_Test),
    pub TearDown: unsafe fn(*mut WeakMapsTest_WeakMapsWithChainedEntries_Test),
    pub TestBody: unsafe fn(*mut WeakMapsTest_WeakMapsWithChainedEntries_Test),
    pub Setup: unsafe fn(*mut WeakMapsTest_WeakMapsWithChainedEntries_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakMapsTest_WeakMapsWithChainedEntries_Test_VTABLE: rt::Const<(
    rt::VTable<WeakMapsTest_WeakMapsWithChainedEntries_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakMapsTest_WeakMapsWithChainedEntries_Test_vtable {
        destroy: WeakMapsTest_WeakMapsWithChainedEntries_Test::dtor,
        delete: |p0| unsafe {
            WeakMapsTest_WeakMapsWithChainedEntries_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakMapsTest_WeakMapsWithChainedEntries_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakMapsTest_WeakMapsWithChainedEntries_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let isolate = WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        let initial_gc_count = Heap::gc_count(Isolate::heap(WithIsolateScopeMixin::<
            WithIsolateMixin_WithCppHeap_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        )));
        let weakmap1 = DirectHandle::<JSWeakMap>::internal_new_T_674_f08ef(Factory::NewJSWeakMap(Isolate::factory(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        )));
        let weakmap2 = DirectHandle::<JSWeakMap>::internal_new_T_674_f08ef(Factory::NewJSWeakMap(Isolate::factory(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        )));
        let mut g1 = Global::<crate::include::v8_object::Object>::new();
        let _g1 = rt::guard(&raw mut g1);
        let mut g2 = Global::<crate::include::v8_object::Object>::new();
        let _g2 = rt::guard(&raw mut g2);
        {
            let _inner_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
            let o1 = crate::include::v8_object::Object::New(isolate);
            PersistentBase::<crate::include::v8_object::Object>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut g1.base,
                isolate,
                &raw const o1,
            );
            PersistentBase::<crate::include::v8_object::Object>::SetWeak(&raw mut g1.base);
            let o2 = crate::include::v8_object::Object::New(isolate);
            PersistentBase::<crate::include::v8_object::Object>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut g2.base,
                isolate,
                &raw const o2,
            );
            PersistentBase::<crate::include::v8_object::Object>::SetWeak(&raw mut g2.base);
            let i_o1 = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&raw const o1),
                false,
            ));
            let i_o2 = DirectHandle::<Object>::new_T_669::<JSReceiver>(Utils::OpenDirectHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(&raw const o2),
                false,
            ));
            let hash1 = Object::GetOrCreateHash(
                i_o1.internal_op_deref_const_1a7e3(),
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )
            .value();
            let hash2 = Object::GetOrCreateHash(
                i_o2.internal_op_deref_const_1a7e3(),
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )
            .value();
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakMap>(weakmap1),
                i_o1,
                i_o2,
                hash1,
            );
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakMap>(weakmap2),
                i_o2,
                i_o1,
                hash2,
            );
        }
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        rt::check!(g1.base.base.IsEmpty(), V8_Fatal, c"g1.IsEmpty()");
        rt::check!(g2.base.base.IsEmpty(), V8_Fatal, c"g2.IsEmpty()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            (*StrongAlias::<GCEpochTag, u32>::base_value_c69e5(&mut Heap::gc_count(Isolate::heap(
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            ))))
            .wrapping_sub(*StrongAlias::<GCEpochTag, u32>::value_const(&raw const initial_gc_count)),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == i_isolate()->heap()->gc_count().value() - initial_gc_count.value()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const WeakMapsTest_WeakMapsWithChainedEntries_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakMapsTest_WeakMapsWithChainedEntries_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakMapsTest_WeakMapsWithChainedEntries_Test_test_info_() {
    *WeakMapsTest_WeakMapsWithChainedEntries_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_775e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakMapsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"WeakMapsWithChainedEntries".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 357);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 357), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/objects/weakmaps-unittest.cc".as_ptr(), 357), unique_ptr_775e::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakMapsTest_WeakMapsWithChainedEntries_Test>>(TestFactoryImpl::<WeakMapsTest_WeakMapsWithChainedEntries_Test>::internal_new_ba1eb());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl WeakMapsTest_WeakMapsWithChainedEntries_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}
