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

use std::ptr;
use crate::lib::memory::{
    UniquePtrDictionaryTestHashMapTest, UniquePtrDictionaryTestHashSetTest, UniquePtrDictionaryTestHashTableRehashTest,
    UniquePtrDictionaryTestMaximumClonedShallowObjectPropertiesTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_eq_4, cmp_eq_impl_object, cmp_ne_impl_tagged_object, v8_fatal,
};
use crate::src::common::globals::{AllocationType, MAX_REGULAR_HEAP_OBJECT_SIZE, MinimumCapacity};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{
    ELEMENTS_START_INDEX, ENTRY_SIZE, HashTable, ObjectHashSet, ObjectHashSetShape, ObjectHashTable,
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
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::test_::unittests::test_utils::{TestWithHeapInternalsAndContext, WithInternalIsolateMixinWithCppHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(DictionaryTest, base: TestWithHeapInternalsAndContext);

impl DictionaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DICTIONARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }

    #[inline]
    pub unsafe fn test_hash_map(&self, mut table: Handle_2<ObjectHashTable>) {
        let factory = WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self).factory();
        let a = <DirectHandle<JSObject>>::from_handle_js_array(factory.new_js_array(
            7,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        let b = <DirectHandle<JSObject>>::from_handle_js_array(factory.new_js_array(
            11,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            table,
            DirectHandle::from_direct_handle_js_object(a),
            DirectHandle::from_direct_handle_js_object(b),
        );
        check_eq_4!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
        let _cmp = cmp_eq_impl_object(table.lookup(DirectHandle::from_direct_handle_js_object(a)), b.deref());
        rt::check!(_cmp, v8_fatal, c"table->Lookup(a) == *b");
        // When the key does not exist in the map, Lookup returns the hole.
        let roots = ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(self));
        let _cmp =
            cmp_eq_impl_the_hole(table.lookup(DirectHandle::from_direct_handle_js_object(b)), roots.the_hole_value());
        rt::check!(_cmp, v8_fatal, c"table->Lookup(b) == roots.the_hole_value()");
        // Keys still have to be valid after objects were moved.
        TestWithHeapInternals::invoke_minor_gc(self);
        check_eq_4!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
        let _cmp = cmp_eq_impl_object(table.lookup(DirectHandle::from_direct_handle_js_object(a)), b.deref());
        rt::check!(_cmp, v8_fatal, c"table->Lookup(a) == *b");
        let _cmp =
            cmp_eq_impl_the_hole(table.lookup(DirectHandle::from_direct_handle_js_object(b)), roots.the_hole_value());
        rt::check!(_cmp, v8_fatal, c"table->Lookup(b) == roots.the_hole_value()");
        // Keys that are overwritten should not change number of elements.
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            table,
            DirectHandle::from_direct_handle_js_object(a),
            DirectHandle::from_handle_js_array(factory.new_js_array(
                13,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )),
        );
        check_eq_4!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
        let _cmp = cmp_ne_impl_tagged_object(table.lookup(DirectHandle::from_direct_handle_js_object(a)), b.deref());
        rt::check!(_cmp, v8_fatal, c"table->Lookup(a) != *b");
        // Keys that have been removed are mapped to the hole.
        let mut was_present = false;
        table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::remove(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            table,
            DirectHandle::from_direct_handle_js_object(a),
            was_present.p(),
        );
        check!(was_present, c"was_present");
        check_eq_4!(0, table.number_of_elements(), c"0 == table->NumberOfElements()");
        let _cmp =
            cmp_eq_impl_the_hole(table.lookup(DirectHandle::from_direct_handle_js_object(a)), roots.the_hole_value());
        rt::check!(_cmp, v8_fatal, c"table->Lookup(a) == roots.the_hole_value()");
        // Keys should map back to their respective values and also should get
        // an identity hash code generated.
        for i in 0..100i32 {
            let key = <DirectHandle<JSReceiver>>::from_handle_js_array(factory.new_js_array(
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            let value = <DirectHandle<JSObject>>::from_handle_js_array(factory.new_js_array(
                11,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            table = ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::put(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                table,
                DirectHandle::from_direct_handle_js_receiver(key),
                DirectHandle::from_direct_handle_js_object(value),
            );
            check_eq_3!(table.number_of_elements(), i + 1, c"table->NumberOfElements() == i + 1");
            check!(table.find_entry::<Isolate, DirectHandle<Object, Handle<Object>>, { ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase, ObjectHashTableShapeBase>(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self), DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(key)).is_found(), c"table->FindEntry(isolate(), key).is_found()");
            let _cmp =
                cmp_eq_impl_object(table.lookup(DirectHandle::from_direct_handle_js_receiver(key)), value.deref());
            rt::check!(_cmp, v8_fatal, c"table->Lookup(key) == *value");
            check!(is_smi_object(key.get_identity_hash()), c"IsSmi(key->GetIdentityHash())");
        }
        // Keys never added to the map which already have an identity hash
        // code should not be found.
        for _ in 0..100i32 {
            let key = <DirectHandle<JSReceiver>>::from_handle_js_array(factory.new_js_array(
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            check!(
                is_smi_smi(key.get_or_create_identity_hash(
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
                )),
                c"IsSmi(key->GetOrCreateIdentityHash(isolate()))"
            );
            check!(table.find_entry::<Isolate, DirectHandle<Object, Handle<Object>>, { ENTRY_SIZE }, { ELEMENTS_START_INDEX }, { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK }, ObjectHashTableShapeBase, ObjectHashTableShapeBase>(WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self), DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(key)).is_not_found(), c"table->FindEntry(isolate(), key).is_not_found()");
            let _cmp = cmp_eq_impl_the_hole(
                table.lookup(DirectHandle::from_direct_handle_js_receiver(key)),
                roots.the_hole_value(),
            );
            rt::check!(_cmp, v8_fatal, c"table->Lookup(key) == roots.the_hole_value()");
            check!(is_smi_object(key.get_identity_hash()), c"IsSmi(key->GetIdentityHash())");
        }
        // Keys that don't have an identity hash should not be found and also
        // should not get an identity hash code generated.
        for _ in 0..100i32 {
            let key = <DirectHandle<JSReceiver>>::from_handle_js_array(factory.new_js_array(
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            let _cmp = cmp_eq_impl_the_hole(
                table.lookup(DirectHandle::from_direct_handle_js_receiver(key)),
                roots.the_hole_value(),
            );
            rt::check!(_cmp, v8_fatal, c"table->Lookup(key) == roots.the_hole_value()");
            let identity_hash = key.get_identity_hash();
            let _cmp = cmp_eq_impl_object_undefined(roots.undefined_value(), identity_hash);
            rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == identity_hash");
        }
    }

    #[inline]
    pub unsafe fn test_hash_set(&self, mut table: Handle_2<ObjectHashSet>) {
        let factory = WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self).factory();
        let a = <DirectHandle<JSObject>>::from_handle_js_array(factory.new_js_array(
            7,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        let b = <DirectHandle<JSObject>>::from_handle_js_array(factory.new_js_array(
            11,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        table = ObjectHashSet::add(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            table,
            DirectHandle::from_direct_handle_js_object(a),
        );
        check_eq_4!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
        check!(
            table.has(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                DirectHandle::from_direct_handle_js_object(a)
            ),
            c"table->Has(isolate(), a)"
        );
        check!(
            !table.has(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                DirectHandle::from_direct_handle_js_object(b)
            ),
            c"!table->Has(isolate(), b)"
        );
        // Keys still have to be valid after objects were moved.
        TestWithHeapInternals::invoke_minor_gc(self);
        check_eq_4!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
        check!(
            table.has(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                DirectHandle::from_direct_handle_js_object(a)
            ),
            c"table->Has(isolate(), a)"
        );
        check!(
            !table.has(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                DirectHandle::from_direct_handle_js_object(b)
            ),
            c"!table->Has(isolate(), b)"
        );
        // Keys that are overwritten should not change number of elements.
        table = ObjectHashSet::add(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            table,
            DirectHandle::from_direct_handle_js_object(a),
        );
        check_eq_4!(1, table.number_of_elements(), c"1 == table->NumberOfElements()");
        check!(
            table.has(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                DirectHandle::from_direct_handle_js_object(a)
            ),
            c"table->Has(isolate(), a)"
        );
        check!(
            !table.has(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                DirectHandle::from_direct_handle_js_object(b)
            ),
            c"!table->Has(isolate(), b)"
        );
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
            let key = <DirectHandle<JSReceiver>>::from_handle_js_array(factory.new_js_array(
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            table = ObjectHashSet::add(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                table,
                DirectHandle::from_direct_handle_js_receiver(key),
            );
            check_eq_3!(table.number_of_elements(), i + 2, c"table->NumberOfElements() == i + 2");
            check!(
                table.has(
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                    DirectHandle::from_direct_handle_js_receiver(key)
                ),
                c"table->Has(isolate(), key)"
            );
            check!(is_smi_object(key.get_identity_hash()), c"IsSmi(key->GetIdentityHash())");
        }
        // Keys never added to the map which already have an identity hash
        // code should not be found.
        for _ in 0..100i32 {
            let key = <DirectHandle<JSReceiver>>::from_handle_js_array(factory.new_js_array(
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            check!(
                is_smi_smi(key.get_or_create_identity_hash(
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
                )),
                c"IsSmi(key->GetOrCreateIdentityHash(isolate()))"
            );
            check!(
                !table.has(
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                    DirectHandle::from_direct_handle_js_receiver(key)
                ),
                c"!table->Has(isolate(), key)"
            );
            check!(is_smi_object(key.get_identity_hash()), c"IsSmi(key->GetIdentityHash())");
        }
        // Keys that don't have an identity hash should not be found and also
        // should not get an identity hash code generated.
        for _ in 0..100i32 {
            let key = <DirectHandle<JSReceiver>>::from_handle_js_array(factory.new_js_array(
                7,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ));
            check!(
                !table.has(
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                    DirectHandle::from_direct_handle_js_receiver(key)
                ),
                c"!table->Has(isolate(), key)"
            );
            let identity_hash = key.get_identity_hash();
            let _cmp = cmp_eq_impl_object_undefined(
                ReadOnlyRoots::from_heap(TestWithHeapInternals::heap(self)).undefined_value(),
                identity_hash,
            );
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
    type_info: ptr::null(),
    slots: DictionaryTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestHashMapTest {
    pub base: DictionaryTest,
}

rt::derives!(DictionaryTestHashMapTest, base: DictionaryTest);

impl DictionaryTestHashMapTest {
    pub unsafe fn test_body(&self) {
        self.test_hash_map(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            23,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HashMap".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    223,
                ))
                .0,
            ),
            get_type_id_dictionary_test(),
            SuiteApiResolver::<DictionaryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                223,
            ),
            SuiteApiResolver::<DictionaryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                223,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDictionaryTestHashMapTest>(
                    TestFactoryImpl::<DictionaryTestHashMapTest>::new_dictionary_test_hash_map_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DictionaryTestHashMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DictionaryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DICTIONARY_TEST_HASH_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DictionaryTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: DictionaryTestHashMapTestVtable {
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
pub struct DictionaryTestHashSetTest {
    pub base: DictionaryTest,
}

rt::derives!(DictionaryTestHashSetTest, base: DictionaryTest);

impl DictionaryTestHashSetTest {
    pub unsafe fn test_body(&self) {
        self.test_hash_set(HashTable::<ObjectHashSet, ObjectHashSetShape>::make_isolate(
            WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
            23,
            AllocationType::Young,
            MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
        ));
    }
}

pub static DICTIONARY_TEST_HASH_SET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dictionary_test_hash_set_test_test_info() {
    *DICTIONARY_TEST_HASH_SET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HashSet".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    227,
                ))
                .0,
            ),
            get_type_id_dictionary_test(),
            SuiteApiResolver::<DictionaryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                227,
            ),
            SuiteApiResolver::<DictionaryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                227,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDictionaryTestHashSetTest>(
                    TestFactoryImpl::<DictionaryTestHashSetTest>::new_dictionary_test_hash_set_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DictionaryTestHashSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DictionaryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DICTIONARY_TEST_HASH_SET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DictionaryTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: DictionaryTestHashSetTestVtable {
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
pub struct ObjectHashTableTest {
    pub table: Tagged<ObjectHashTable>,
}

impl ObjectHashTableTest {
    #[inline]
    pub unsafe fn new(o: Tagged<ObjectHashTable>) -> Self { Self { table: o } }

    /// For every object, add a `->` operator which returns a pointer to this
    /// object. This will allow smoother transition between T and Tagged<T>.
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn insert(&self, entry: InternalIndex, key: i32, value: i32) {
        self.table.set(HashTable::<ObjectHashTable, ObjectHashTableShape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry) as u32, Smi::from_int(key));
        self.table.set(HashTable::<ObjectHashTable, ObjectHashTableShape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry).wrapping_add(1) as u32, Smi::from_int(value));
    }

    #[inline]
    pub unsafe fn lookup(&self, key: i32, isolate: Ptr<Isolate>) -> i32 {
        let key_obj = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(key).base),
            isolate,
        );
        Smi::to_int(self.table.lookup(key_obj))
    }

    #[inline]
    pub unsafe fn capacity(&self) -> i32 { self.table.capacity() as i32 }

    #[inline]
    pub unsafe fn rehash(&self) {
        self.table.rehash::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }, ObjectHashTableShapeBase, 2, { ObjectHashTableShapeBase::ENTRY_SIZE }>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTestHashTableRehashTest {
    pub base: DictionaryTest,
}

rt::derives!(DictionaryTestHashTableRehashTest, base: DictionaryTest);

impl DictionaryTestHashTableRehashTest {
    pub unsafe fn test_body(&self) {
        // Test almost filled table.
        let table =
            <DirectHandle<ObjectHashTable>>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                100,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let t = ObjectHashTableTest::new(table.deref());
        let capacity = t.arrow().capacity();
        for i in 0..capacity.wrapping_sub(1) {
            t.arrow().insert(InternalIndex::new(i as usize), i.wrapping_mul(i), i);
        }
        t.arrow().rehash();
        for i in 0..capacity.wrapping_sub(1) {
            check_eq!(
                i,
                t.arrow().lookup(
                    i.wrapping_mul(i),
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
                ),
                c"i == t->lookup(i * i, isolate())"
            );
        }
        // Test half-filled table.
        let table =
            <DirectHandle<ObjectHashTable>>::from_handle(HashTable::<ObjectHashTable, ObjectHashTableShape>::make(
                WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self),
                100,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            ));
        let t = ObjectHashTableTest::new(table.deref());
        let capacity = t.arrow().capacity();
        for i in 0..capacity / 2 {
            t.arrow().insert(InternalIndex::new(i as usize), i.wrapping_mul(i), i);
        }
        t.arrow().rehash();
        for i in 0..capacity / 2 {
            check_eq!(
                i,
                t.arrow().lookup(
                    i.wrapping_mul(i),
                    WithInternalIsolateMixinWithCppHeap::isolate_test_with_platform_with_cpp_heap(self)
                ),
                c"i == t->lookup(i * i, isolate())"
            );
        }
    }
}

pub static DICTIONARY_TEST_HASH_TABLE_REHASH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dictionary_test_hash_table_rehash_test_test_info() {
    *DICTIONARY_TEST_HASH_TABLE_REHASH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"HashTableRehash".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    258,
                ))
                .0,
            ),
            get_type_id_dictionary_test(),
            SuiteApiResolver::<DictionaryTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                258,
            ),
            SuiteApiResolver::<DictionaryTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/dictionary-unittest.cc".p(),
                258,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDictionaryTestHashTableRehashTest>(
                    TestFactoryImpl::<DictionaryTestHashTableRehashTest>::new_dictionary_test_hash_table_rehash_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DictionaryTestHashTableRehashTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DictionaryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DICTIONARY_TEST_HASH_TABLE_REHASH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DictionaryTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DictionaryTestHashTableRehashTestVtable {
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
pub struct DictionaryTestMaximumClonedShallowObjectPropertiesTest {
    pub base: DictionaryTest,
}

rt::derives!(DictionaryTestMaximumClonedShallowObjectPropertiesTest, base: DictionaryTest);

impl DictionaryTestMaximumClonedShallowObjectPropertiesTest {
    pub unsafe fn test_body(&self) {
        // Assert that a NameDictionary with MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES is
        // not in large-object space.
        let max_literal_index: i32 = 4101;
        let _cmp = <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(max_literal_index)
            <= MAX_REGULAR_HEAP_OBJECT_SIZE;
        rt::check!(
            _cmp,
            v8_fatal,
            c"NameDictionary::OffsetOfElementAt(max_literal_index) <= kMaxRegularHeapObjectSize"
        );
    }
}

pub static DICTIONARY_TEST_MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dictionary_test_maximum_cloned_shallow_object_properties_test_test_info() {
    *DICTIONARY_TEST_MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DictionaryTest".p(), rt::zeroed!(allocator<i8>))).0), c"MaximumClonedShallowObjectProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/dictionary-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 296)).0), get_type_id_dictionary_test(), SuiteApiResolver::<DictionaryTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/dictionary-unittest.cc".p(), 296), SuiteApiResolver::<DictionaryTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/dictionary-unittest.cc".p(), 296), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDictionaryTestMaximumClonedShallowObjectPropertiesTest>(TestFactoryImpl::<DictionaryTestMaximumClonedShallowObjectPropertiesTest>::new_dictionary_test_maximum_cloned_shallow_object_properties_test())).0).release().cast())
    };
}

impl DictionaryTestMaximumClonedShallowObjectPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DictionaryTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DICTIONARY_TEST_MAXIMUM_CLONED_SHALLOW_OBJECT_PROPERTIES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DictionaryTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: DictionaryTestMaximumClonedShallowObjectPropertiesTestVtable {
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
