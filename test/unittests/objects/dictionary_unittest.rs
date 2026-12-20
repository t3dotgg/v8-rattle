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

use crate::lib::memory::{
    UniquePtrDictionaryTestHashMapTest, UniquePtrDictionaryTestHashSetTest, UniquePtrDictionaryTestHashTableRehashTest,
    UniquePtrDictionaryTestMaximumClonedShallowObjectPropertiesTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{
    check, check_eq, cmp_eq_impl_13, cmp_eq_impl_i32_2, cmp_eq_impl_object, cmp_le_impl_i32, cmp_ne_impl_object,
    v8_fatal,
};
use crate::src::common::globals::{AllocationType, MAX_REGULAR_HEAP_OBJECT_SIZE, MinimumCapacity};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, HashTable, HashTableBase, ObjectHashSet, ObjectHashSetShape, ObjectHashTable,
    ObjectHashTableBase, ObjectHashTableShape, ObjectHashTableShapeBase,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::object_predicates::{is_smi_object, is_smi_smi};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_object_undefined, cmp_eq_impl_the_hole};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_dictionary_test;
use crate::test_::unittests::heap::heap_utils::WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest {
    pub base: WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >,
}

impl DictionaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::construct(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
        *(this as *mut *const rt::Table) = &raw const DICTIONARY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(this as *mut WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>);
    }

    #[inline]
    pub unsafe fn test_hash_map(this: *mut Self, mut table: Handle<ObjectHashTable>) {
        let factory =
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                >,
            ));
        let a = DirectHandle::<JSObject>::from_handle_js_array(Factory::new_js_array(
            factory,
            7,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        let b = DirectHandle::<JSObject>::from_handle_js_array(Factory::new_js_array(
            factory,
            11,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), table, DirectHandle::<Object>::from_direct_handle_js_object(a), DirectHandle::<Object>::from_direct_handle_js_object(b));
        let _cmp =
            cmp_eq_impl_i32_2(1, HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"1 == table->NumberOfElements()");
        let _cmp = cmp_eq_impl_object::<JSObject>(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle_js_object(a),
            ),
            b.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"table->Lookup(a) == *b");
        // When the key does not exist in the map, Lookup returns the hole.
        let roots = ReadOnlyRoots::from_heap(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin));
        let _cmp = cmp_eq_impl_the_hole(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle_js_object(b),
            ),
            roots.the_hole_value(),
        );
        rt::check!(_cmp, v8_fatal, c"table->Lookup(b) == roots.the_hole_value()");
        // Keys still have to be valid after objects were moved.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let _cmp =
            cmp_eq_impl_i32_2(1, HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"1 == table->NumberOfElements()");
        let _cmp = cmp_eq_impl_object::<JSObject>(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle_js_object(a),
            ),
            b.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"table->Lookup(a) == *b");
        let _cmp = cmp_eq_impl_the_hole(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle_js_object(b),
            ),
            roots.the_hole_value(),
        );
        rt::check!(_cmp, v8_fatal, c"table->Lookup(b) == roots.the_hole_value()");
        // Keys that are overwritten should not change number of elements.
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), table, DirectHandle::<Object>::from_direct_handle_js_object(a), DirectHandle::<Object>::from_handle_js_array(Factory::new_js_array(factory, 13, ElementsKind::TERMINAL_FAST_ELEMENTS_KIND, AllocationType::Young)));
        let _cmp =
            cmp_eq_impl_i32_2(1, HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"1 == table->NumberOfElements()");
        let _cmp = cmp_ne_impl_object::<JSObject>(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle_js_object(a),
            ),
            b.deref(),
        );
        rt::check!(_cmp, v8_fatal, c"table->Lookup(a) != *b");
        // Keys that have been removed are mapped to the hole.
        let mut was_present = false;
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::remove(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), table, DirectHandle::<Object>::from_direct_handle_js_object(a), &raw mut was_present);
        check!(was_present, c"was_present");
        let _cmp =
            cmp_eq_impl_i32_2(0, HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"0 == table->NumberOfElements()");
        let _cmp = cmp_eq_impl_the_hole(
            ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_direct_handle_js_object(a),
            ),
            roots.the_hole_value(),
        );
        rt::check!(_cmp, v8_fatal, c"table->Lookup(a) == roots.the_hole_value()");
        // Keys should map back to their respective values and also should get
        // an identity hash code generated.
        for i in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::from_handle_js_array(Factory::new_js_array(
                factory,
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            let value = DirectHandle::<JSObject>::from_handle_js_array(Factory::new_js_array(
                factory,
                11,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), table, DirectHandle::<Object>::from_direct_handle_js_receiver(key), DirectHandle::<Object>::from_direct_handle_js_object(value));
            let _cmp = cmp_eq_impl_13::<u32, i32>(
                HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase),
                i + 1,
            );
            rt::check!(_cmp, v8_fatal, c"table->NumberOfElements() == i + 1");
            check!(HashTable::<ObjectHashTable, ObjectHashTableShape>::find_entry::<DirectHandle<Object>, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase, ObjectHashTableShapeBase>(table.arrow().arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>, WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_receiver(key)).is_found(), c"table->FindEntry(isolate(), key).is_found()");
            let _cmp = cmp_eq_impl_object::<JSObject>(
                ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                    table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::from_direct_handle_js_receiver(key),
                ),
                value.deref(),
            );
            rt::check!(_cmp, v8_fatal, c"table->Lookup(key) == *value");
            check!(
                is_smi_object(JSReceiver::get_identity_hash(key.arrow().arrow().arrow())),
                c"IsSmi(key->GetIdentityHash())"
            );
        }
        // Keys never added to the map which already have an identity hash
        // code should not be found.
        for _ in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::from_handle_js_array(Factory::new_js_array(
                factory,
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            check!(
                is_smi_smi(
                    JSReceiver::get_or_create_identity_hash(
                        key.arrow().arrow().arrow(),
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                ),
                c"IsSmi(key->GetOrCreateIdentityHash(isolate()))"
            );
            check!(HashTable::<ObjectHashTable, ObjectHashTableShape>::find_entry::<DirectHandle<Object>, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase, ObjectHashTableShapeBase>(table.arrow().arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>, WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_receiver(key)).is_not_found(), c"table->FindEntry(isolate(), key).is_not_found()");
            let _cmp = cmp_eq_impl_the_hole(
                ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                    table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::from_direct_handle_js_receiver(key),
                ),
                roots.the_hole_value(),
            );
            rt::check!(_cmp, v8_fatal, c"table->Lookup(key) == roots.the_hole_value()");
            check!(
                is_smi_object(JSReceiver::get_identity_hash(key.arrow().arrow().arrow())),
                c"IsSmi(key->GetIdentityHash())"
            );
        }
        // Keys that don't have an identity hash should not be found and also
        // should not get an identity hash code generated.
        for _ in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::from_handle_js_array(Factory::new_js_array(
                factory,
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            let _cmp = cmp_eq_impl_the_hole(
                ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
                    table.arrow().arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                    DirectHandle::<Object>::from_direct_handle_js_receiver(key),
                ),
                roots.the_hole_value(),
            );
            rt::check!(_cmp, v8_fatal, c"table->Lookup(key) == roots.the_hole_value()");
            let identity_hash = JSReceiver::get_identity_hash(key.arrow().arrow().arrow());
            let _cmp = cmp_eq_impl_object_undefined(roots.undefined_value(), identity_hash);
            rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == identity_hash");
        }
    }

    #[inline]
    pub unsafe fn test_hash_set(this: *mut Self, mut table: Handle<ObjectHashSet>) {
        let factory =
            Isolate::factory(WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                >,
            ));
        let a = DirectHandle::<JSObject>::from_handle_js_array(Factory::new_js_array(
            factory,
            7,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        let b = DirectHandle::<JSObject>::from_handle_js_array(Factory::new_js_array(
            factory,
            11,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        table = ObjectHashSet::add(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), table, DirectHandle::<Object>::from_direct_handle_js_object(a));
        let _cmp =
            cmp_eq_impl_i32_2(1, HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"1 == table->NumberOfElements()");
        check!(ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_object(a)), c"table->Has(isolate(), a)");
        check!(!ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_object(b)), c"!table->Has(isolate(), b)");
        // Keys still have to be valid after objects were moved.
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::invoke_minor_gc(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        let _cmp =
            cmp_eq_impl_i32_2(1, HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"1 == table->NumberOfElements()");
        check!(ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_object(a)), c"table->Has(isolate(), a)");
        check!(!ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_object(b)), c"!table->Has(isolate(), b)");
        // Keys that are overwritten should not change number of elements.
        table = ObjectHashSet::add(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), table, DirectHandle::<Object>::from_direct_handle_js_object(a));
        let _cmp =
            cmp_eq_impl_i32_2(1, HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase));
        rt::check!(_cmp, v8_fatal, c"1 == table->NumberOfElements()");
        check!(ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_object(a)), c"table->Has(isolate(), a)");
        check!(!ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_object(b)), c"!table->Has(isolate(), b)");
        // Keys that have been removed are mapped to the hole.
        // TODO(cbruni): not implemented yet.
        // bool was_present = false;
        // table = HashSet::Remove(table, a, &was_present);
        // CHECK(was_present);
        // CHECK_EQ(0, table->NumberOfElements());
        // CHECK(!table->has(a));
        // CHECK(!table->has(b));

        // Keys should map back to their respective values and also should get
        // an identity hash code generated.
        for i in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::from_handle_js_array(Factory::new_js_array(
                factory,
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            table = ObjectHashSet::add(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), table, DirectHandle::<Object>::from_direct_handle_js_receiver(key));
            let _cmp = cmp_eq_impl_13::<u32, i32>(
                HashTableBase::number_of_elements(table.arrow().arrow() as *const HashTableBase),
                i + 2,
            );
            rt::check!(_cmp, v8_fatal, c"table->NumberOfElements() == i + 2");
            check!(ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_receiver(key)), c"table->Has(isolate(), key)");
            check!(
                is_smi_object(JSReceiver::get_identity_hash(key.arrow().arrow().arrow())),
                c"IsSmi(key->GetIdentityHash())"
            );
        }
        // Keys never added to the map which already have an identity hash
        // code should not be found.
        for _ in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::from_handle_js_array(Factory::new_js_array(
                factory,
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            check!(
                is_smi_smi(
                    JSReceiver::get_or_create_identity_hash(
                        key.arrow().arrow().arrow(),
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        >::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                            >
                        )
                    )
                ),
                c"IsSmi(key->GetOrCreateIdentityHash(isolate()))"
            );
            check!(!ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_receiver(key)), c"!table->Has(isolate(), key)");
            check!(
                is_smi_object(JSReceiver::get_identity_hash(key.arrow().arrow().arrow())),
                c"IsSmi(key->GetIdentityHash())"
            );
        }
        // Keys that don't have an identity hash should not be found and also
        // should not get an identity hash code generated.
        for _ in 0..100i32 {
            let key = DirectHandle::<JSReceiver>::from_handle_js_array(Factory::new_js_array(
                factory,
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            check!(!ObjectHashSet::has(table.arrow().arrow(), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), DirectHandle::<Object>::from_direct_handle_js_receiver(key)), c"!table->Has(isolate(), key)");
            let identity_hash = JSReceiver::get_identity_hash(key.arrow().arrow().arrow());
            let _cmp = cmp_eq_impl_object_undefined(ReadOnlyRoots::from_heap(WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::heap(this as *const WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin)).undefined_value(), identity_hash);
            rt::check!(_cmp, v8_fatal, c"ReadOnlyRoots(heap()).undefined_value() == identity_hash");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTest),
    pub delete: unsafe fn(*mut DictionaryTest),
    pub set_up: unsafe fn(*mut DictionaryTest),
    pub tear_down: unsafe fn(*mut DictionaryTest),
    pub test_body: unsafe fn(*mut DictionaryTest),
    pub setup: unsafe fn(*mut DictionaryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEST_VTABLE: rt::Const<(rt::VTable<DictionaryTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTestVtable {
        destroy: DictionaryTest::destroy,
        delete: |p0| unsafe {
            DictionaryTest::destroy(p0);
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
pub struct DictionaryTestHashMapTest {
    pub base: DictionaryTest,
}

impl DictionaryTestHashMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        DictionaryTest::test_hash_map(this as *mut DictionaryTest, HashTable::<ObjectHashTable, ObjectHashTableShape>::make(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), 23, AllocationType::Young, MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY));
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrDictionaryTestHashMapTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"HashMap".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_dictionary_test(),
                SuiteApiResolver::<DictionaryTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                    223,
                ),
                SuiteApiResolver::<DictionaryTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                    223,
                ),
                UniquePtrDictionaryTestHashMapTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTestHashMapTest>>(
                        TestFactoryImplVtable::<DictionaryTestHashMapTest>::new_dictionary_test_hash_map_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DictionaryTestHashMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DictionaryTest::construct(this as *mut DictionaryTest);
        *(this as *mut *const rt::Table) =
            &raw const DICTIONARY_TEST_HASH_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DictionaryTest::destroy(this as *mut DictionaryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestHashMapTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTestHashMapTest),
    pub delete: unsafe fn(*mut DictionaryTestHashMapTest),
    pub set_up: unsafe fn(*mut DictionaryTestHashMapTest),
    pub tear_down: unsafe fn(*mut DictionaryTestHashMapTest),
    pub test_body: unsafe fn(*mut DictionaryTestHashMapTest),
    pub setup: unsafe fn(*mut DictionaryTestHashMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEST_HASH_MAP_TEST_VTABLE: rt::Const<(rt::VTable<DictionaryTestHashMapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DictionaryTestHashMapTestVtable {
            destroy: DictionaryTestHashMapTest::destroy,
            delete: |p0| unsafe {
                DictionaryTestHashMapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DictionaryTestHashMapTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestHashSetTest {
    pub base: DictionaryTest,
}

impl DictionaryTestHashSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        DictionaryTest::test_hash_set(this as *mut DictionaryTest, HashTable::<ObjectHashSet, ObjectHashSetShape>::make(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), 23, AllocationType::Young, MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY));
    }
}

pub static DICTIONARY_TEST_HASH_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dictionary_test_hash_set_test_test_info() {
    *DICTIONARY_TEST_HASH_SET_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrDictionaryTestHashSetTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"HashSet".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_dictionary_test(),
                SuiteApiResolver::<DictionaryTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                    227,
                ),
                SuiteApiResolver::<DictionaryTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                    227,
                ),
                UniquePtrDictionaryTestHashSetTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTestHashSetTest>>(
                        TestFactoryImplVtable::<DictionaryTestHashSetTest>::new_dictionary_test_hash_set_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DictionaryTestHashSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DictionaryTest::construct(this as *mut DictionaryTest);
        *(this as *mut *const rt::Table) =
            &raw const DICTIONARY_TEST_HASH_SET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DictionaryTest::destroy(this as *mut DictionaryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestHashSetTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTestHashSetTest),
    pub delete: unsafe fn(*mut DictionaryTestHashSetTest),
    pub set_up: unsafe fn(*mut DictionaryTestHashSetTest),
    pub tear_down: unsafe fn(*mut DictionaryTestHashSetTest),
    pub test_body: unsafe fn(*mut DictionaryTestHashSetTest),
    pub setup: unsafe fn(*mut DictionaryTestHashSetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEST_HASH_SET_TEST_VTABLE: rt::Const<(rt::VTable<DictionaryTestHashSetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DictionaryTestHashSetTestVtable {
            destroy: DictionaryTestHashSetTest::destroy,
            delete: |p0| unsafe {
                DictionaryTestHashSetTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DictionaryTestHashSetTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableTest {
    pub table: Tagged<ObjectHashTable>,
}

impl ObjectHashTableTest {
    #[inline]
    pub unsafe fn new(o: Tagged<ObjectHashTable>) -> Self { Self { table: o } }

    /// For every object, add a `->` operator which returns a pointer to this
    /// object. This will allow smoother transition between T and Tagged<T>.
    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn insert(this: *mut Self, entry: InternalIndex, key: i32, value: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            (*this).table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<ObjectHashTable, ObjectHashTableShape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(
                entry,
            ) as u32,
            Smi::from_int(key),
        );
        <TaggedArrayBase<FixedArray, Object>>::set((*this).table.arrow() as *mut TaggedArrayBase<FixedArray, Object>, HashTable::<ObjectHashTable, ObjectHashTableShape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry).wrapping_add(1) as u32, Smi::from_int(value));
    }

    #[inline]
    pub unsafe fn lookup(this: *mut Self, key: i32, isolate: *mut Isolate) -> i32 {
        let key_obj = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(key).base),
            isolate,
        );
        Smi::to_int(ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::lookup(
            (*this).table.arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
            key_obj,
        ))
    }

    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> i32 {
        HashTableBase::capacity((*this).table.arrow() as *const HashTableBase) as i32
    }

    #[inline]
    pub unsafe fn rehash(this: *mut Self) {
        HashTable::<ObjectHashTable, ObjectHashTableShape>::rehash::<ObjectHashTableShapeBase>(
            (*this).table.arrow() as *mut HashTable<ObjectHashTable, ObjectHashTableShape>
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestHashTableRehashTest {
    pub base: DictionaryTest,
}

impl DictionaryTestHashTableRehashTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test almost filled table.
        let table = DirectHandle::<ObjectHashTable>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), 100, AllocationType::Young, MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY));
        let mut t = ObjectHashTableTest::new(table.deref());
        let capacity = ObjectHashTableTest::capacity(ObjectHashTableTest::arrow(&raw mut t));
        for i in 0..capacity.wrapping_sub(1) {
            ObjectHashTableTest::insert(
                ObjectHashTableTest::arrow(&raw mut t),
                InternalIndex::new(i as usize),
                i.wrapping_mul(i),
                i,
            );
        }
        ObjectHashTableTest::rehash(ObjectHashTableTest::arrow(&raw mut t));
        for i in 0..capacity.wrapping_sub(1) {
            check_eq!(i, ObjectHashTableTest::lookup(ObjectHashTableTest::arrow(&raw mut t), i.wrapping_mul(i), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>)), c"i == t->lookup(i * i, isolate())");
        }
        // Test half-filled table.
        let table = DirectHandle::<ObjectHashTable>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>), 100, AllocationType::Young, MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY));
        let mut t = ObjectHashTableTest::new(table.deref());
        let capacity = ObjectHashTableTest::capacity(ObjectHashTableTest::arrow(&raw mut t));
        for i in 0..capacity / 2 {
            ObjectHashTableTest::insert(
                ObjectHashTableTest::arrow(&raw mut t),
                InternalIndex::new(i as usize),
                i.wrapping_mul(i),
                i,
            );
        }
        ObjectHashTableTest::rehash(ObjectHashTableTest::arrow(&raw mut t));
        for i in 0..capacity / 2 {
            check_eq!(i, ObjectHashTableTest::lookup(ObjectHashTableTest::arrow(&raw mut t), i.wrapping_mul(i), WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>)), c"i == t->lookup(i * i, isolate())");
        }
    }
}

pub static DICTIONARY_TEST_HASH_TABLE_REHASH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dictionary_test_hash_table_rehash_test_test_info() {
    *DICTIONARY_TEST_HASH_TABLE_REHASH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDictionaryTestHashTableRehashTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HashTableRehash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_dictionary_test(),
            SuiteApiResolver::<DictionaryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                258,
            ),
            SuiteApiResolver::<DictionaryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                258,
            ),
            UniquePtrDictionaryTestHashTableRehashTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTestHashTableRehashTest>>(TestFactoryImplVtable::<DictionaryTestHashTableRehashTest>::new_dictionary_test_hash_table_rehash_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTestHashTableRehashTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DictionaryTest::construct(this as *mut DictionaryTest);
        *(this as *mut *const rt::Table) =
            &raw const DICTIONARY_TEST_HASH_TABLE_REHASH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DictionaryTest::destroy(this as *mut DictionaryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestHashTableRehashTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTestHashTableRehashTest),
    pub delete: unsafe fn(*mut DictionaryTestHashTableRehashTest),
    pub set_up: unsafe fn(*mut DictionaryTestHashTableRehashTest),
    pub tear_down: unsafe fn(*mut DictionaryTestHashTableRehashTest),
    pub test_body: unsafe fn(*mut DictionaryTestHashTableRehashTest),
    pub setup: unsafe fn(*mut DictionaryTestHashTableRehashTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEST_HASH_TABLE_REHASH_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTestHashTableRehashTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTestHashTableRehashTestVtable {
        destroy: DictionaryTestHashTableRehashTest::destroy,
        delete: |p0| unsafe {
            DictionaryTestHashTableRehashTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DictionaryTestHashTableRehashTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestMaximumClonedShallowObjectPropertiesTest {
    pub base: DictionaryTest,
}

impl DictionaryTestMaximumClonedShallowObjectPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Assert that a NameDictionary with MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES is
        // not in large-object space.
        let max_literal_index: i32 = 4101;
        let _cmp = cmp_le_impl_i32(
            <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(max_literal_index),
            MAX_REGULAR_HEAP_OBJECT_SIZE,
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"NameDictionary::OffsetOfElementAt(max_literal_index) <= kMaxRegularHeapObjectSize"
        );
    }
}

pub static DICTIONARY_TEST_MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dictionary_test_maximum_cloned_shallow_object_properties_test_test_info() {
    *DICTIONARY_TEST_MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDictionaryTestMaximumClonedShallowObjectPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DictionaryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MaximumClonedShallowObjectProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_dictionary_test(),
            SuiteApiResolver::<DictionaryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver::<DictionaryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".as_ptr(),
                296,
            ),
            UniquePtrDictionaryTestMaximumClonedShallowObjectPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DictionaryTestMaximumClonedShallowObjectPropertiesTest>>(TestFactoryImplVtable::<DictionaryTestMaximumClonedShallowObjectPropertiesTest>::new_dictionary_test_maximum_cloned_shallow_object_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTestMaximumClonedShallowObjectPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DictionaryTest::construct(this as *mut DictionaryTest);
        *(this as *mut *const rt::Table) =
            &raw const DICTIONARY_TEST_MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DictionaryTest::destroy(this as *mut DictionaryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestMaximumClonedShallowObjectPropertiesTestVtable {
    pub destroy: unsafe fn(*mut DictionaryTestMaximumClonedShallowObjectPropertiesTest),
    pub delete: unsafe fn(*mut DictionaryTestMaximumClonedShallowObjectPropertiesTest),
    pub set_up: unsafe fn(*mut DictionaryTestMaximumClonedShallowObjectPropertiesTest),
    pub tear_down: unsafe fn(*mut DictionaryTestMaximumClonedShallowObjectPropertiesTest),
    pub test_body: unsafe fn(*mut DictionaryTestMaximumClonedShallowObjectPropertiesTest),
    pub setup:
        unsafe fn(*mut DictionaryTestMaximumClonedShallowObjectPropertiesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DICTIONARY_TEST_MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<DictionaryTestMaximumClonedShallowObjectPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTestMaximumClonedShallowObjectPropertiesTestVtable {
        destroy: DictionaryTestMaximumClonedShallowObjectPropertiesTest::destroy,
        delete: |p0| unsafe {
            DictionaryTestMaximumClonedShallowObjectPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DictionaryTestMaximumClonedShallowObjectPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
