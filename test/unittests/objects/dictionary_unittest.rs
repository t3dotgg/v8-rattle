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
// From test/unittests/objects/dictionary-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_051e_1051e, __Cr_unique_ptr_37eb_f37eb, make_unique_T_712, unique_ptr_23c9, unique_ptr_5012,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    CmpLEImpl_i32_i32, CmpNEImpl_Tagged_Object_ref, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_i32_455_c5fa3, base_CmpEQImpl_Tagged_Object_ref_T_424_497c1, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::common::globals::{USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, kMaxRegularHeapObjectSize};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{
    HashTable, HashTableBase, ObjectHashSet, ObjectHashSetShape, ObjectHashTable, ObjectHashTableBase,
    ObjectHashTableShape, ObjectHashTableShapeBase, internal_kMaxCapacity_4b0f4, internal_kMaxCapacity_f9eeb,
    kElementsStartIndex, kEntrySize,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::object_predicates::{IsSmi, IsSmi_Tagged_Object};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_6b82, CmpEQImpl_b0b8};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_DictionaryTest;
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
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
pub struct DictionaryTest {
    pub base: WithContextMixin<TestWithHeapInternals>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_vtable {
    pub destroy: unsafe fn(*mut DictionaryTest),
    pub delete: unsafe fn(*mut DictionaryTest),
    pub SetUp: unsafe fn(*mut DictionaryTest),
    pub TearDown: unsafe fn(*mut DictionaryTest),
    pub TestBody: unsafe fn(*mut DictionaryTest),
    pub Setup: unsafe fn(*mut DictionaryTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTest_VTABLE: rt::Const<(rt::VTable<DictionaryTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTest_vtable {
        destroy: DictionaryTest::dtor,
        delete: |p0| unsafe {
            DictionaryTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) = &raw const DictionaryTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }

    #[inline]
    pub unsafe fn TestHashMap_ObjectHashTable(this: *mut Self, mut table: Handle<ObjectHashTable>) {
        let factory = Isolate::factory(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        ));
        let a = DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
            factory,
            7,
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        let b = DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
            factory,
            11,
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            table,
            DirectHandle::<Object>::new_T_669::<JSObject>(a),
            DirectHandle::<Object>::new_T_669::<JSObject>(b),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<JSObject>(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                table.internal_op_arrow_const_e867b().op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<JSObject>(a),
            ),
            b.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"table->Lookup(a) == *b");
        // When the key does not exist in the map, Lookup returns the hole.
        let roots = ReadOnlyRoots::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals));
        let _cmp = CmpEQImpl_b0b8(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                table.internal_op_arrow_const_e867b().op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<JSObject>(b),
            ),
            roots.the_hole_value(),
        );
        rt::check!(_cmp, V8_Fatal, c"table->Lookup(b) == roots.the_hole_value()");
        // Keys still have to be valid after objects were moved.
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<JSObject>(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                table.internal_op_arrow_const_e867b().op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<JSObject>(a),
            ),
            b.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"table->Lookup(a) == *b");
        let _cmp = CmpEQImpl_b0b8(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                table.internal_op_arrow_const_e867b().op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<JSObject>(b),
            ),
            roots.the_hole_value(),
        );
        rt::check!(_cmp, V8_Fatal, c"table->Lookup(b) == roots.the_hole_value()");
        // Keys that are overwritten should not change number of elements.
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            table,
            DirectHandle::<Object>::new_T_669::<JSObject>(a),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
                factory,
                13,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            )),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
        let _cmp = CmpNEImpl_Tagged_Object_ref::<JSObject>(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                table.internal_op_arrow_const_e867b().op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<JSObject>(a),
            ),
            b.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"table->Lookup(a) != *b");
        // Keys that have been removed are mapped to the hole.
        let mut was_present = false;
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Remove(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            table,
            DirectHandle::<Object>::new_T_669::<JSObject>(a),
            &raw mut was_present,
        );
        rt::check!(was_present, V8_Fatal, c"was_present");
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            0,
            HashTableBase::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfElements()");
        let _cmp = CmpEQImpl_b0b8(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                table.internal_op_arrow_const_e867b().op_arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::new_T_669::<JSObject>(a),
            ),
            roots.the_hole_value(),
        );
        rt::check!(_cmp, V8_Fatal, c"table->Lookup(a) == roots.the_hole_value()");
        // Keys should map back to their respective values and also should get
        // an identity hash code generated.
        for i in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
                factory,
                7,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            let value = DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
                factory,
                11,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::Put(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), table, DirectHandle::<Object>::new_T_669::<JSReceiver>(key), DirectHandle::<Object>::new_T_669::<JSObject>(value));
            let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
                HashTableBase::NumberOfElements(
                    table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
                ),
                i.wrapping_add(1),
            );
            rt::check!(_cmp, V8_Fatal, c"table->NumberOfElements() == i + 1");
            rt::check!(HashTable::<ObjectHashTable, ObjectHashTableShape>::FindEntry_Isolate_DirectHandle_Object(table.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>, WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSReceiver>(key)).is_found(), V8_Fatal, c"table->FindEntry(isolate(), key).is_found()");
            let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<JSObject>(
                ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                    table.internal_op_arrow_const_e867b().op_arrow()
                        as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::new_T_669::<JSReceiver>(key),
                ),
                value.internal_op_deref_const_6bcd5(),
            );
            rt::check!(_cmp, V8_Fatal, c"table->Lookup(key) == *value");
            rt::check!(
                IsSmi_Tagged_Object(JSReceiver::GetIdentityHash(
                    key.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )),
                V8_Fatal,
                c"IsSmi(key->GetIdentityHash())"
            );
        }
        // Keys never added to the map which already have an identity hash
        // code should not be found.
        for _ in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
                factory,
                7,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            rt::check!(IsSmi(JSReceiver::GetOrCreateIdentityHash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>))), V8_Fatal, c"IsSmi(key->GetOrCreateIdentityHash(isolate()))");
            rt::check!(HashTable::<ObjectHashTable, ObjectHashTableShape>::FindEntry_Isolate_DirectHandle_Object(table.internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>, WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSReceiver>(key)).is_not_found(), V8_Fatal, c"table->FindEntry(isolate(), key).is_not_found()");
            let _cmp = CmpEQImpl_b0b8(
                ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                    table.internal_op_arrow_const_e867b().op_arrow()
                        as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::new_T_669::<JSReceiver>(key),
                ),
                roots.the_hole_value(),
            );
            rt::check!(_cmp, V8_Fatal, c"table->Lookup(key) == roots.the_hole_value()");
            rt::check!(
                IsSmi_Tagged_Object(JSReceiver::GetIdentityHash(
                    key.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )),
                V8_Fatal,
                c"IsSmi(key->GetIdentityHash())"
            );
        }
        // Keys that don't have an identity hash should not be found and also
        // should not get an identity hash code generated.
        for _ in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
                factory,
                7,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            let _cmp = CmpEQImpl_b0b8(
                ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                    table.internal_op_arrow_const_e867b().op_arrow()
                        as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::new_T_669::<JSReceiver>(key),
                ),
                roots.the_hole_value(),
            );
            rt::check!(_cmp, V8_Fatal, c"table->Lookup(key) == roots.the_hole_value()");
            let identity_hash = JSReceiver::GetIdentityHash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _cmp = CmpEQImpl_6b82(roots.undefined_value(), identity_hash);
            rt::check!(_cmp, V8_Fatal, c"roots.undefined_value() == identity_hash");
        }
    }

    #[inline]
    pub unsafe fn TestHashSet_ObjectHashSet(this: *mut Self, mut table: Handle<ObjectHashSet>) {
        let factory = Isolate::factory(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(
            this as *const WithInternalIsolateMixin<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >,
        ));
        let a = DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
            factory,
            7,
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        let b = DirectHandle::<JSObject>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
            factory,
            11,
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        ));
        table = ObjectHashSet::Add(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            table,
            DirectHandle::<Object>::new_T_669::<JSObject>(a),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
        rt::check!(ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSObject>(a)), V8_Fatal, c"table->Has(isolate(), a)");
        rt::check!(!ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSObject>(b)), V8_Fatal, c"!table->Has(isolate(), b)");
        // Keys still have to be valid after objects were moved.
        TestWithHeapInternals::InvokeMinorGC(this as *mut TestWithHeapInternals);
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
        rt::check!(ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSObject>(a)), V8_Fatal, c"table->Has(isolate(), a)");
        rt::check!(!ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSObject>(b)), V8_Fatal, c"!table->Has(isolate(), b)");
        // Keys that are overwritten should not change number of elements.
        table = ObjectHashSet::Add(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            table,
            DirectHandle::<Object>::new_T_669::<JSObject>(a),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(
            1,
            HashTableBase::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
        rt::check!(ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSObject>(a)), V8_Fatal, c"table->Has(isolate(), a)");
        rt::check!(!ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSObject>(b)), V8_Fatal, c"!table->Has(isolate(), b)");
        // Keys that have been removed are mapped to the hole.
        // TODO(cbruni): not implemented yet.
        // bool was_present = false;
        // table = HashSet::Remove(table, a, &was_present);
        // CHECK(was_present);
        // CHECK_EQ(0, table->NumberOfElements());
        // CHECK(!table->Has(a));
        // CHECK(!table->Has(b));

        // Keys should map back to their respective values and also should get
        // an identity hash code generated.
        for i in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
                factory,
                7,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            table = ObjectHashSet::Add(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), table, DirectHandle::<Object>::new_T_669::<JSReceiver>(key));
            let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
                HashTableBase::NumberOfElements(
                    table.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
                ),
                i.wrapping_add(2),
            );
            rt::check!(_cmp, V8_Fatal, c"table->NumberOfElements() == i + 2");
            rt::check!(ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSReceiver>(key)), V8_Fatal, c"table->Has(isolate(), key)");
            rt::check!(
                IsSmi_Tagged_Object(JSReceiver::GetIdentityHash(
                    key.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )),
                V8_Fatal,
                c"IsSmi(key->GetIdentityHash())"
            );
        }
        // Keys never added to the map which already have an identity hash
        // code should not be found.
        for _ in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
                factory,
                7,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            rt::check!(IsSmi(JSReceiver::GetOrCreateIdentityHash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>))), V8_Fatal, c"IsSmi(key->GetOrCreateIdentityHash(isolate()))");
            rt::check!(!ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSReceiver>(key)), V8_Fatal, c"!table->Has(isolate(), key)");
            rt::check!(
                IsSmi_Tagged_Object(JSReceiver::GetIdentityHash(
                    key.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                )),
                V8_Fatal,
                c"IsSmi(key->GetIdentityHash())"
            );
        }
        // Keys that don't have an identity hash should not be found and also
        // should not get an identity hash code generated.
        for _ in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::internal_new_T_674_84c5b::<JSArray>(Factory::NewJSArray(
                factory,
                7,
                TERMINAL_FAST_ELEMENTS_KIND,
                allocation_type::kYoung,
            ));
            rt::check!(!ObjectHashSet::Has(table.internal_op_arrow_const_e867b().op_arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<Object>::new_T_669::<JSReceiver>(key)), V8_Fatal, c"!table->Has(isolate(), key)");
            let identity_hash = JSReceiver::GetIdentityHash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let _cmp = CmpEQImpl_6b82(
                ReadOnlyRoots::new(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)).undefined_value(),
                identity_hash,
            );
            rt::check!(_cmp, V8_Fatal, c"ReadOnlyRoots(heap()).undefined_value() == identity_hash");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_HashMap_Test {
    pub base: DictionaryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_HashMap_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTest_HashMap_Test),
    pub delete: unsafe fn(*mut DictionaryTest_HashMap_Test),
    pub SetUp: unsafe fn(*mut DictionaryTest_HashMap_Test),
    pub TearDown: unsafe fn(*mut DictionaryTest_HashMap_Test),
    pub TestBody: unsafe fn(*mut DictionaryTest_HashMap_Test),
    pub Setup: unsafe fn(*mut DictionaryTest_HashMap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTest_HashMap_Test_VTABLE: rt::Const<(rt::VTable<DictionaryTest_HashMap_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DictionaryTest_HashMap_Test_vtable {
            destroy: DictionaryTest_HashMap_Test::dtor,
            delete: |p0| unsafe {
                DictionaryTest_HashMap_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DictionaryTest_HashMap_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DictionaryTest_HashMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DictionaryTest::ctor(this as *mut DictionaryTest);
        *(this as *mut *const rt::Table) = &raw const DictionaryTest_HashMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        DictionaryTest::TestHashMap_ObjectHashTable(this as *mut DictionaryTest, HashTable::<ObjectHashTable, ObjectHashTableShape>::New::<{ internal_kMaxCapacity_4b0f4 }, { kEntrySize }, { kElementsStartIndex }>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), 23, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY));
    }
}

pub static DictionaryTest_HashMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTest_HashMap_Test_test_info_() {
    *DictionaryTest_HashMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_37eb_f37eb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    223,
                );
                t_2.live()
            },
            GetTypeId_DictionaryTest(),
            SuiteApiResolver::<DictionaryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                223,
            ),
            SuiteApiResolver::<DictionaryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                223,
            ),
            __Cr_unique_ptr_37eb_f37eb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DictionaryTest_HashMap_Test>>(TestFactoryImpl::<
                    DictionaryTest_HashMap_Test,
                >::internal_new_04ee1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTest_HashMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DictionaryTest::dtor(this as *mut DictionaryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_HashSet_Test {
    pub base: DictionaryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_HashSet_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTest_HashSet_Test),
    pub delete: unsafe fn(*mut DictionaryTest_HashSet_Test),
    pub SetUp: unsafe fn(*mut DictionaryTest_HashSet_Test),
    pub TearDown: unsafe fn(*mut DictionaryTest_HashSet_Test),
    pub TestBody: unsafe fn(*mut DictionaryTest_HashSet_Test),
    pub Setup: unsafe fn(*mut DictionaryTest_HashSet_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTest_HashSet_Test_VTABLE: rt::Const<(rt::VTable<DictionaryTest_HashSet_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DictionaryTest_HashSet_Test_vtable {
            destroy: DictionaryTest_HashSet_Test::dtor,
            delete: |p0| unsafe {
                DictionaryTest_HashSet_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DictionaryTest_HashSet_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DictionaryTest_HashSet_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DictionaryTest::ctor(this as *mut DictionaryTest);
        *(this as *mut *const rt::Table) = &raw const DictionaryTest_HashSet_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        DictionaryTest::TestHashSet_ObjectHashSet(this as *mut DictionaryTest, HashTable::<ObjectHashSet, ObjectHashSetShape>::New::<{ internal_kMaxCapacity_f9eeb }, { HashTable::<ObjectHashSet, ObjectHashSetShape>::internal_kEntrySize_12a2c }, { HashTable::<ObjectHashSet, ObjectHashSetShape>::internal_kElementsStartIndex_d7850 }>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), 23, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY));
    }
}

pub static DictionaryTest_HashSet_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTest_HashSet_Test_test_info_() {
    *DictionaryTest_HashSet_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5012);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            GetTypeId_DictionaryTest(),
            SuiteApiResolver::<DictionaryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<DictionaryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                227,
            ),
            unique_ptr_5012::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DictionaryTest_HashSet_Test>>(TestFactoryImpl::<
                    DictionaryTest_HashSet_Test,
                >::internal_new_99a8d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTest_HashSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DictionaryTest::dtor(this as *mut DictionaryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableTest {
    pub table_: internal_Tagged_c3d49<ObjectHashTable>,
}

impl ObjectHashTableTest {
    #[inline]
    pub unsafe fn new(o: internal_Tagged_c3d49<ObjectHashTable>) -> Self { Self { table_: o } }

    /// For every object, add a `->` operator which returns a pointer to this
    /// object. This will allow smoother transition between T and Tagged<T>.
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn insert(this: *mut Self, entry: InternalIndex, key: i32, value: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            (*this).table_.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<ObjectHashTable, ObjectHashTableShape>::EntryToIndex::<{ kEntrySize }, { kElementsStartIndex }>(
                entry,
            ) as u32,
            Smi::FromInt(key),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            (*this).table_.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<ObjectHashTable, ObjectHashTableShape>::EntryToIndex::<{ kEntrySize }, { kElementsStartIndex }>(
                entry,
            )
            .wrapping_add(1) as u32,
            Smi::FromInt(value),
        );
    }

    #[inline]
    pub unsafe fn lookup(this: *mut Self, key: i32, isolate: *mut Isolate) -> i32 {
        let key_obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(key).base),
            isolate,
        );
        Smi::ToInt(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_fec92(
                (*this).table_.op_arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                key_obj,
            ),
        )
    }

    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> i32 {
        HashTableBase::Capacity((*this).table_.op_arrow() as *const HashTableBase) as i32
    }

    #[inline]
    pub unsafe fn Rehash(this: *mut Self) {
        HashTable::<ObjectHashTable, ObjectHashTableShape>::internal_Rehash_dc9c5::<
            { kEntrySize },
            { kElementsStartIndex },
            2,
            { ObjectHashTableShapeBase::kEntrySize },
        >((*this).table_.op_arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_HashTableRehash_Test {
    pub base: DictionaryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_HashTableRehash_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTest_HashTableRehash_Test),
    pub delete: unsafe fn(*mut DictionaryTest_HashTableRehash_Test),
    pub SetUp: unsafe fn(*mut DictionaryTest_HashTableRehash_Test),
    pub TearDown: unsafe fn(*mut DictionaryTest_HashTableRehash_Test),
    pub TestBody: unsafe fn(*mut DictionaryTest_HashTableRehash_Test),
    pub Setup: unsafe fn(*mut DictionaryTest_HashTableRehash_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTest_HashTableRehash_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTest_HashTableRehash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTest_HashTableRehash_Test_vtable {
        destroy: DictionaryTest_HashTableRehash_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTest_HashTableRehash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTest_HashTableRehash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTest_HashTableRehash_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DictionaryTest::ctor(this as *mut DictionaryTest);
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTest_HashTableRehash_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test almost filled table.
        let table = DirectHandle::<ObjectHashTable>::internal_new_T_674_f08ef(HashTable::<
            ObjectHashTable,
            ObjectHashTableShape,
        >::New::<
            { internal_kMaxCapacity_4b0f4 },
            { kEntrySize },
            { kElementsStartIndex },
        >(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            100,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        let mut t = ObjectHashTableTest::new(table.internal_op_deref_const_6bcd5());
        let capacity = ObjectHashTableTest::capacity(ObjectHashTableTest::op_arrow(&raw mut t));
        for i in 0..capacity.wrapping_sub(1) {
            ObjectHashTableTest::insert(
                ObjectHashTableTest::op_arrow(&raw mut t),
                InternalIndex::new(i as usize),
                i.wrapping_mul(i),
                i,
            );
        }
        ObjectHashTableTest::Rehash(ObjectHashTableTest::op_arrow(&raw mut t));
        for i in 0..capacity.wrapping_sub(1) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(i, ObjectHashTableTest::lookup(ObjectHashTableTest::op_arrow(&raw mut t), i.wrapping_mul(i), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>)));
            rt::check!(_cmp, V8_Fatal, c"i == t->lookup(i * i, isolate())");
        }
        // Test half-filled table.
        let table = DirectHandle::<ObjectHashTable>::internal_new_T_674_f08ef(HashTable::<
            ObjectHashTable,
            ObjectHashTableShape,
        >::New::<
            { internal_kMaxCapacity_4b0f4 },
            { kEntrySize },
            { kElementsStartIndex },
        >(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
                0,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            ),
            100,
            allocation_type::kYoung,
            USE_DEFAULT_MINIMUM_CAPACITY,
        ));
        let mut t = ObjectHashTableTest::new(table.internal_op_deref_const_6bcd5());
        let capacity = ObjectHashTableTest::capacity(ObjectHashTableTest::op_arrow(&raw mut t));
        for i in 0..capacity / 2 {
            ObjectHashTableTest::insert(
                ObjectHashTableTest::op_arrow(&raw mut t),
                InternalIndex::new(i as usize),
                i.wrapping_mul(i),
                i,
            );
        }
        ObjectHashTableTest::Rehash(ObjectHashTableTest::op_arrow(&raw mut t));
        for i in 0..capacity / 2 {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(i, ObjectHashTableTest::lookup(ObjectHashTableTest::op_arrow(&raw mut t), i.wrapping_mul(i), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::isolate::<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>)));
            rt::check!(_cmp, V8_Fatal, c"i == t->lookup(i * i, isolate())");
        }
    }
}

pub static DictionaryTest_HashTableRehash_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTest_HashTableRehash_Test_test_info_() {
    *DictionaryTest_HashTableRehash_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_23c9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HashTableRehash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    258,
                );
                t_2.live()
            },
            GetTypeId_DictionaryTest(),
            SuiteApiResolver::<DictionaryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<DictionaryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                258,
            ),
            unique_ptr_23c9::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<DictionaryTest_HashTableRehash_Test>>(TestFactoryImpl::<
                        DictionaryTest_HashTableRehash_Test,
                    >::internal_new_76924(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTest_HashTableRehash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DictionaryTest::dtor(this as *mut DictionaryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_MaximumClonedShallowObjectProperties_Test {
    pub base: DictionaryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest_MaximumClonedShallowObjectProperties_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTest_MaximumClonedShallowObjectProperties_Test),
    pub delete: unsafe fn(*mut DictionaryTest_MaximumClonedShallowObjectProperties_Test),
    pub SetUp: unsafe fn(*mut DictionaryTest_MaximumClonedShallowObjectProperties_Test),
    pub TearDown: unsafe fn(*mut DictionaryTest_MaximumClonedShallowObjectProperties_Test),
    pub TestBody: unsafe fn(*mut DictionaryTest_MaximumClonedShallowObjectProperties_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTest_MaximumClonedShallowObjectProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTest_MaximumClonedShallowObjectProperties_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTest_MaximumClonedShallowObjectProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTest_MaximumClonedShallowObjectProperties_Test_vtable {
        destroy: DictionaryTest_MaximumClonedShallowObjectProperties_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTest_MaximumClonedShallowObjectProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTest_MaximumClonedShallowObjectProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTest_MaximumClonedShallowObjectProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DictionaryTest::ctor(this as *mut DictionaryTest);
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTest_MaximumClonedShallowObjectProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Assert that a NameDictionary with kMaximumClonedShallowObjectProperties is
        // not in large-object space.
        let max_literal_index: i32 = 4101;
        let _cmp = CmpLEImpl_i32_i32(
            <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(max_literal_index),
            kMaxRegularHeapObjectSize,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"NameDictionary::OffsetOfElementAt(max_literal_index) <= kMaxRegularHeapObjectSize"
        );
    }
}

pub static DictionaryTest_MaximumClonedShallowObjectProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DictionaryTest_MaximumClonedShallowObjectProperties_Test_test_info_() {
    *DictionaryTest_MaximumClonedShallowObjectProperties_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_051e_1051e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaximumClonedShallowObjectProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    296,
                );
                t_2.live()
            },
            GetTypeId_DictionaryTest(),
            SuiteApiResolver::<DictionaryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver::<DictionaryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                296,
            ),
            __Cr_unique_ptr_051e_1051e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DictionaryTest_MaximumClonedShallowObjectProperties_Test>>(
                    TestFactoryImpl::<DictionaryTest_MaximumClonedShallowObjectProperties_Test>::internal_new_078d8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTest_MaximumClonedShallowObjectProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DictionaryTest::dtor(this as *mut DictionaryTest); }
}
