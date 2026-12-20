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
// From test/unittests/objects/weaksets-unittest.cc

use crate::instance_types;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1fd0_11fd0, __Cr_unique_ptr_c9b9_41e4dffb9497c9b9, make_unique_T_712, unique_ptr_51c9,
    unique_ptr_c13d,
};
use crate::lib::__utility::pair::{pair_Handle_Object_ptr_i32, pair_Persistent_Value_ptr_i32};
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_i32_T_443_64a3b};
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, new_js_object_type};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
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
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::hash_table::{EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_collection::{JSWeakCollection, JSWeakSet};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WeakSetsTest;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest_vtable {
    pub destroy: unsafe fn(*mut WeakSetsTest),
    pub delete: unsafe fn(*mut WeakSetsTest),
    pub SetUp: unsafe fn(*mut WeakSetsTest),
    pub TearDown: unsafe fn(*mut WeakSetsTest),
    pub TestBody: unsafe fn(*mut WeakSetsTest),
    pub Setup: unsafe fn(*mut WeakSetsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakSetsTest_VTABLE: rt::Const<(rt::VTable<WeakSetsTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTest_vtable {
        destroy: WeakSetsTest::dtor,
        delete: |p0| unsafe {
            WeakSetsTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakSetsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const WeakSetsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }

    #[inline]
    pub unsafe fn AllocateJSWeakSet(this: *mut Self) -> Handle<JSWeakSet> {
        let factory =
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ));
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::NewContextfulMapForCurrentContext(
            factory,
            instance_types::JS_WEAK_SET_TYPE,
            JSWeakCollection::kHeaderSize,
            TERMINAL_FAST_ELEMENTS_KIND,
            0,
            allocation_type::kMap,
        ));
        let weakset_obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
            factory,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let weakset = Handle::<JSWeakSet>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSWeakSet>(
                weakset_obj.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        // Do not leak handles for the hash table, it would make entries strong.
        {
            let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )));
            let table = DirectHandle::<EphemeronHashTable>::internal_new_T_674_f08ef(HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_New_Isolate_Isolate_ptr_u32_AllocationType_MinimumCapacity__b68e6(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>), 1, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY));
            JSWeakCollection::set_table(
                weakset.internal_op_arrow_const_e867b().op_arrow() as *mut JSWeakCollection,
                Tagged_Object::new_TaggedImpl_1_usize(table.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        weakset
    }
}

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
pub struct WeakSetsTest_WeakSet_Weakness_Test {
    pub base: WeakSetsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest_WeakSet_Weakness_Test_vtable {
    pub destroy: unsafe fn(*mut WeakSetsTest_WeakSet_Weakness_Test),
    pub delete: unsafe fn(*mut WeakSetsTest_WeakSet_Weakness_Test),
    pub SetUp: unsafe fn(*mut WeakSetsTest_WeakSet_Weakness_Test),
    pub TearDown: unsafe fn(*mut WeakSetsTest_WeakSet_Weakness_Test),
    pub TestBody: unsafe fn(*mut WeakSetsTest_WeakSet_Weakness_Test),
    pub Setup: unsafe fn(*mut WeakSetsTest_WeakSet_Weakness_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakSetsTest_WeakSet_Weakness_Test_VTABLE: rt::Const<(
    rt::VTable<WeakSetsTest_WeakSet_Weakness_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTest_WeakSet_Weakness_Test_vtable {
        destroy: WeakSetsTest_WeakSet_Weakness_Test::dtor,
        delete: |p0| unsafe {
            WeakSetsTest_WeakSet_Weakness_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakSetsTest_WeakSet_Weakness_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakSetsTest_WeakSet_Weakness_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).incremental_marking, false);
        let factory =
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        ));
        let weakset = WeakSetsTest::AllocateJSWeakSet(this as *mut WeakSetsTest);
        let global_handles =
            Isolate::global_handles(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ));
        // Keep global reference to the key.
        let mut key: Handle<Object> = {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )));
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
        // Put entry into weak set.
        {
            let _inner_scope_2 = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )));
            let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(23),
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            );
            let hash = Object::GetOrCreateHash(
                key.internal_op_deref_const_2e33d(),
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )
            .value();
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::internal_new_T_674_84c5b::<JSWeakSet>(weakset),
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
                DirectHandle::<Object>::new_T_669::<Smi>(smi),
                hash,
            );
        }
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        // Force a full GC.
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *NumberOfWeakCalls.p());
        rt::check!(_cmp, V8_Fatal, c"0 == NumberOfWeakCalls");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            0,
            HashTableBase::NumberOfDeletedElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()");
        // Make the global reference to the key weak.
        let mut handle_and_id = pair_Handle_Object_ptr_i32::__Cr_new_T_T_155_a811d(&raw mut key, 1234);
        GlobalHandles::MakeWeak_usize_ptr(
            key.base.location(),
            &raw mut handle_and_id as *mut rt::c_void,
            Some(WeakPointerCallback),
            weak_callback_type::kParameter,
        );
        rt::check!(GlobalHandles::IsWeak(key.base.location()), V8_Fatal, c"global_handles->IsWeak(key.location())");
        // We need to invoke GC without stack here, otherwise the object may survive.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(
            no_stack_scanning,
            Isolate::heap(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            )),
        );
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *NumberOfWeakCalls.p());
        rt::check!(_cmp, V8_Fatal, c"1 == NumberOfWeakCalls");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            0,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfDeletedElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakSetsTest::ctor(this as *mut WeakSetsTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakSetsTest_WeakSet_Weakness_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakSetsTest_WeakSet_Weakness_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakSetsTest_WeakSet_Weakness_Test_test_info_() {
    *WeakSetsTest_WeakSet_Weakness_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1fd0_11fd0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakSetsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakSet_Weakness".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTypeId_WeakSetsTest(),
            SuiteApiResolver::<WeakSetsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<WeakSetsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                76,
            ),
            __Cr_unique_ptr_1fd0_11fd0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakSetsTest_WeakSet_Weakness_Test>>(TestFactoryImpl::<
                    WeakSetsTest_WeakSet_Weakness_Test,
                >::internal_new_26c33(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakSetsTest_WeakSet_Weakness_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakSetsTest::dtor(this as *mut WeakSetsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest_WeakSet_Shrinking_Test {
    pub base: WeakSetsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest_WeakSet_Shrinking_Test_vtable {
    pub destroy: unsafe fn(*mut WeakSetsTest_WeakSet_Shrinking_Test),
    pub delete: unsafe fn(*mut WeakSetsTest_WeakSet_Shrinking_Test),
    pub SetUp: unsafe fn(*mut WeakSetsTest_WeakSet_Shrinking_Test),
    pub TearDown: unsafe fn(*mut WeakSetsTest_WeakSet_Shrinking_Test),
    pub TestBody: unsafe fn(*mut WeakSetsTest_WeakSet_Shrinking_Test),
    pub Setup: unsafe fn(*mut WeakSetsTest_WeakSet_Shrinking_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakSetsTest_WeakSet_Shrinking_Test_VTABLE: rt::Const<(
    rt::VTable<WeakSetsTest_WeakSet_Shrinking_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTest_WeakSet_Shrinking_Test_vtable {
        destroy: WeakSetsTest_WeakSet_Shrinking_Test::dtor,
        delete: |p0| unsafe {
            WeakSetsTest_WeakSet_Shrinking_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakSetsTest_WeakSet_Shrinking_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakSetsTest_WeakSet_Shrinking_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let factory =
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        ));
        let weakset = DirectHandle::<JSWeakSet>::internal_new_T_674_f08ef(WeakSetsTest::AllocateJSWeakSet(
            this as *mut WeakSetsTest,
        ));
        // Check initial capacity.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            32,
            HashTableBase::Capacity(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == Cast<EphemeronHashTable>(weakset->table())->Capacity()");
        // Fill up weak set to trigger capacity change.
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )));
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
                let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
                    Smi::FromInt(i),
                    WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    ),
                );
                let hash = Object::GetOrCreateHash(
                    Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base),
                    WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    ),
                )
                .value();
                JSWeakCollection::Set(
                    DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakSet>(weakset),
                    DirectHandle::<Object>::new_T_669::<JSObject>(object),
                    DirectHandle::<Object>::new_T_669::<Smi>(smi),
                    hash,
                );
            }
        }
        // Check increased capacity.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            128,
            HashTableBase::Capacity(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"128 == Cast<EphemeronHashTable>(weakset->table())->Capacity()");
        // Force a full GC.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            32,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            0,
            HashTableBase::NumberOfDeletedElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()");
        TestWithHeapInternals::InvokeAtomicMajorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            0,
            HashTableBase::NumberOfElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == Cast<EphemeronHashTable>(weakset->table())->NumberOfElements()");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            32,
            HashTableBase::NumberOfDeletedElements(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == Cast<EphemeronHashTable>(weakset->table())->NumberOfDeletedElements()");
        // Check shrunk capacity.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            32,
            HashTableBase::Capacity(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<EphemeronHashTable>(
                    JSWeakCollection::table(
                        weakset.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSWeakCollection
                    ),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HashTableBase,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == Cast<EphemeronHashTable>(weakset->table())->Capacity()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakSetsTest::ctor(this as *mut WeakSetsTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakSetsTest_WeakSet_Shrinking_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WeakSetsTest_WeakSet_Shrinking_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakSetsTest_WeakSet_Shrinking_Test_test_info_() {
    *WeakSetsTest_WeakSet_Shrinking_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c13d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WeakSetsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WeakSet_Shrinking".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    127,
                );
                t_2.live()
            },
            GetTypeId_WeakSetsTest(),
            SuiteApiResolver::<WeakSetsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                127,
            ),
            SuiteApiResolver::<WeakSetsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                127,
            ),
            unique_ptr_c13d::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WeakSetsTest_WeakSet_Shrinking_Test>>(TestFactoryImpl::<
                        WeakSetsTest_WeakSet_Shrinking_Test,
                    >::internal_new_5cb6a(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WeakSetsTest_WeakSet_Shrinking_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakSetsTest::dtor(this as *mut WeakSetsTest); }
}

/// Test that weak set values on an evacuation candidate which are not reachable
/// by other paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest_WeakSet_Regress2060a_Test {
    pub base: WeakSetsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest_WeakSet_Regress2060a_Test_vtable {
    pub destroy: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060a_Test),
    pub delete: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060a_Test),
    pub SetUp: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060a_Test),
    pub TearDown: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060a_Test),
    pub TestBody: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060a_Test),
    pub Setup: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060a_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakSetsTest_WeakSet_Regress2060a_Test_VTABLE: rt::Const<(
    rt::VTable<WeakSetsTest_WeakSet_Regress2060a_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTest_WeakSet_Regress2060a_Test_vtable {
        destroy: WeakSetsTest_WeakSet_Regress2060a_Test::dtor,
        delete: |p0| unsafe {
            WeakSetsTest_WeakSet_Regress2060a_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakSetsTest_WeakSet_Regress2060a_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakSetsTest_WeakSet_Regress2060a_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).compact_on_every_full_gc, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false); // For SimulateFullSpace.
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let factory =
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ));
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        ));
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
        let weakset = DirectHandle::<JSWeakSet>::internal_new_T_674_f08ef(WeakSetsTest::AllocateJSWeakSet(
            this as *mut WeakSetsTest,
        ));
        // Start second old-space page so that values land on evacuation candidate.
        let this_1 = Heap::old_space(heap) as *mut PagedSpaceBase;
        let first_page: *mut NormalPage = PagedSpaceBase::first_page(this_1);
        TestWithHeapInternals::SimulateFullSpace(Heap::old_space(heap) as *mut PagedSpace);
        // Fill up weak set with values on an evacuation candidate.
        {
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin_WithCppHeap_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            )));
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
                    WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    ),
                )
                .value();
                JSWeakCollection::Set(
                    DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakSet>(weakset),
                    DirectHandle::<Object>::new_T_669::<JSObject>(key),
                    DirectHandle::<Object>::new_T_669::<JSObject>(object),
                    hash,
                );
            }
        }
        // Force compacting garbage collection.
        rt::check!((*v8_flags.p()).compact_on_every_full_gc.to_bool(), V8_Fatal, c"v8_flags.compact_on_every_full_gc");
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakSetsTest::ctor(this as *mut WeakSetsTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakSetsTest_WeakSet_Regress2060a_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that weak set values on an evacuation candidate which are not reachable
        // by other paths are correctly recorded in the slots buffer.
    }
}

pub static WeakSetsTest_WeakSet_Regress2060a_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakSetsTest_WeakSet_Regress2060a_Test_test_info_() {
    *WeakSetsTest_WeakSet_Regress2060a_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_51c9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WeakSetsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WeakSet_Regress2060a".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        167,
                    );
                    t_2.live()
                },
                GetTypeId_WeakSetsTest(),
                SuiteApiResolver::<WeakSetsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                    167,
                ),
                SuiteApiResolver::<WeakSetsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                    167,
                ),
                unique_ptr_51c9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakSetsTest_WeakSet_Regress2060a_Test>>(
                        TestFactoryImpl::<WeakSetsTest_WeakSet_Regress2060a_Test>::internal_new_1e025(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WeakSetsTest_WeakSet_Regress2060a_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakSetsTest::dtor(this as *mut WeakSetsTest); }
}

/// Test that weak set keys on an evacuation candidate which are reachable by
/// other strong paths are correctly recorded in the slots buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest_WeakSet_Regress2060b_Test {
    pub base: WeakSetsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakSetsTest_WeakSet_Regress2060b_Test_vtable {
    pub destroy: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060b_Test),
    pub delete: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060b_Test),
    pub SetUp: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060b_Test),
    pub TearDown: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060b_Test),
    pub TestBody: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060b_Test),
    pub Setup: unsafe fn(*mut WeakSetsTest_WeakSet_Regress2060b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WeakSetsTest_WeakSet_Regress2060b_Test_VTABLE: rt::Const<(
    rt::VTable<WeakSetsTest_WeakSet_Regress2060b_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WeakSetsTest_WeakSet_Regress2060b_Test_vtable {
        destroy: WeakSetsTest_WeakSet_Regress2060b_Test::dtor,
        delete: |p0| unsafe {
            WeakSetsTest_WeakSet_Regress2060b_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WeakSetsTest_WeakSet_Regress2060b_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WeakSetsTest_WeakSet_Regress2060b_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).compact.to_bool() {
            return;
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).compact_on_every_full_gc, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false); // For SimulateFullSpace.
        rt::local!(manual_gc_scope, ManualGCScope);
        ManualGCScope::ctor(
            manual_gc_scope,
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
        let _manual_gc_scope = rt::guard(manual_gc_scope);
        let factory =
            Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ));
        let heap = Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        ));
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
        // Fill up weak set with keys on an evacuation candidate.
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
        let weakset = DirectHandle::<JSWeakSet>::internal_new_T_674_f08ef(WeakSetsTest::AllocateJSWeakSet(
            this as *mut WeakSetsTest,
        ));
        for i in 0..32i32 {
            let smi = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(
                Smi::FromInt(i),
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            );
            let hash = Object::GetOrCreateHash(
                Tagged_Object::new_TaggedImpl_1_usize(
                    (*(keys as *mut Handle<JSObject>).offset(i as isize)).internal_op_deref_const_a21ff().base.base,
                ),
                WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                ),
            )
            .value();
            JSWeakCollection::Set(
                DirectHandle::<JSWeakCollection>::new_T_669::<JSWeakSet>(weakset),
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
        // We need to invoke GC without stack, otherwise no compaction is performed.
        rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(no_stack_scanning, heap);
        let _no_stack_scanning = rt::guard(no_stack_scanning);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
        TestWithHeapInternals::InvokeMajorGC(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WeakSetsTest::ctor(this as *mut WeakSetsTest);
        *(this as *mut *const rt::Table) =
            &raw const WeakSetsTest_WeakSet_Regress2060b_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that weak set keys on an evacuation candidate which are reachable by
        // other strong paths are correctly recorded in the slots buffer.
    }
}

pub static WeakSetsTest_WeakSet_Regress2060b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WeakSetsTest_WeakSet_Regress2060b_Test_test_info_() {
    *WeakSetsTest_WeakSet_Regress2060b_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_c9b9_41e4dffb9497c9b9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WeakSetsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WeakSet_Regress2060b".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        206,
                    );
                    t_2.live()
                },
                GetTypeId_WeakSetsTest(),
                SuiteApiResolver::<WeakSetsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                    206,
                ),
                SuiteApiResolver::<WeakSetsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/objects/weaksets-unittest.cc".as_ptr(),
                    206,
                ),
                __Cr_unique_ptr_c9b9_41e4dffb9497c9b9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WeakSetsTest_WeakSet_Regress2060b_Test>>(
                        TestFactoryImpl::<WeakSetsTest_WeakSet_Regress2060b_Test>::internal_new_34e2c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WeakSetsTest_WeakSet_Regress2060b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WeakSetsTest::dtor(this as *mut WeakSetsTest); }
}
