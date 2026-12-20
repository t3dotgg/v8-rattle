// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/orderedhashtable-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_349e_4349e, __Cr_unique_ptr_4357_a4357, __Cr_unique_ptr_51f7_b51f7, __Cr_unique_ptr_665f_c665f,
    __Cr_unique_ptr_6db7_d6db7, __Cr_unique_ptr_a98c_3a98c, __Cr_unique_ptr_b69d_6b69d, __Cr_unique_ptr_ca58_dca58,
    __Cr_unique_ptr_e90d_8e90d, make_unique_T_712, unique_ptr_0d66, unique_ptr_0f3a, unique_ptr_104b, unique_ptr_12c4,
    unique_ptr_18ff, unique_ptr_1f18, unique_ptr_1ff2, unique_ptr_2a64, unique_ptr_2d8d, unique_ptr_35cf,
    unique_ptr_3f97, unique_ptr_50b0, unique_ptr_5715, unique_ptr_57d8, unique_ptr_5e5c, unique_ptr_65f0,
    unique_ptr_6d1c, unique_ptr_76db, unique_ptr_7df4, unique_ptr_8859, unique_ptr_9459, unique_ptr_9e7c,
    unique_ptr_9f93, unique_ptr_a0ad, unique_ptr_aed7, unique_ptr_be37, unique_ptr_cccc, unique_ptr_ccdd,
    unique_ptr_d799, unique_ptr_d92f, unique_ptr_f127,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_Handle_Object;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{
    CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_Tagged_Object_ref_T_424_497c1,
};
use crate::src::common::globals::{allocation_type, kSmallOrderedHashMapMinCapacity, kSmallOrderedHashSetMinCapacity};
use crate::src::copies::base::logging::{CmpEQImpl_0611, CmpEQImpl_5af9};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsOrderedNameDictionary, IsSmallOrderedNameDictionary};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashMapHandler, OrderedHashSet, OrderedHashSetHandler, OrderedHashTable,
    OrderedHashTableHandler, OrderedNameDictionary, OrderedNameDictionaryHandler, SmallOrderedHashMap,
    SmallOrderedHashSet, SmallOrderedHashTable, SmallOrderedHashTableImpl, SmallOrderedNameDictionary,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, READ_ONLY, property_cell_type, property_kind};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref;
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithNativeContext;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithContextMixin, WithInternalIsolateMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithNativeContext, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn CopyHashCode(from: DirectHandle<JSReceiver>, to: DirectHandle<JSReceiver>) {
    let hash = Smi::ToInt(Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(
        from.internal_op_deref_const_6bcd5().base.base,
    )));
    JSReceiver::SetIdentityHash(to.op_arrow().internal_op_arrow_const_e867b().op_arrow(), hash);
}

pub unsafe fn Verify(isolate: *mut Isolate, obj: DirectHandle<HeapObject>) {}

pub unsafe fn Add_OrderedHashMap(
    isolate: *mut Isolate,
    table: Handle<OrderedHashMap>,
    key: Handle<String_>,
    value: Handle<String_>,
    details: PropertyDetails,
) -> Handle<OrderedHashMap> {
    OrderedHashMap::Add(
        isolate,
        table,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(key),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(value),
    )
    .ToHandleChecked()
}

pub unsafe fn Add_OrderedHashSet(
    isolate: *mut Isolate,
    table: Handle<OrderedHashSet>,
    key: Handle<String_>,
    value: Handle<String_>,
    details: PropertyDetails,
) -> Handle<OrderedHashSet> {
    OrderedHashSet::Add_Handle(isolate, table, DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(key))
        .ToHandleChecked()
}

pub unsafe fn Add_OrderedNameDictionary(
    isolate: *mut Isolate,
    table: Handle<OrderedNameDictionary>,
    key: Handle<String_>,
    value: Handle<String_>,
    details: PropertyDetails,
) -> Handle<OrderedNameDictionary> {
    OrderedNameDictionary::Add(
        isolate,
        table,
        DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(key),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<String_>(value),
        details,
    )
    .ToHandleChecked()
}

/// version for
/// OrderedHashMap, OrderedHashSet
pub unsafe fn HasKey<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
    isolate: *mut Isolate,
    table: Handle<T>,
    key: Tagged_Object,
) -> bool {
    OrderedHashTable::<T, N>::HasKey::<M, K, L>(isolate, table.internal_op_deref_const_a21ff(), key)
}

pub unsafe fn HasKey_Handle(isolate: *mut Isolate, table: Handle<OrderedNameDictionary>, key: Tagged_Object) -> bool {
    OrderedNameDictionary::FindEntry::<Isolate>(table.internal_op_arrow_const_e867b().op_arrow(), isolate, key)
        .is_found()
}

/// version for
/// OrderedHashTable, OrderedHashSet
pub unsafe fn Delete<T: Copy, const N: i32, const M: i32, const K: i32, const L: i32>(
    isolate: *mut Isolate,
    table: Handle<T>,
    key: Tagged_Object,
) -> Handle<T> {
    OrderedHashTable::<T, N>::Delete::<M, K, L>(isolate, table.internal_op_deref_const_a21ff(), key);
    table
}

pub unsafe fn Delete_OrderedNameDictionary(
    isolate: *mut Isolate,
    table: Handle<OrderedNameDictionary>,
    key: Tagged_Object,
) -> Handle<OrderedNameDictionary> {
    // OrderedNameDictionary doesn't have Delete, but only DeleteEntry, which
    // requires the key to be deleted to be present
    let entry =
        OrderedNameDictionary::FindEntry::<Isolate>(table.internal_op_arrow_const_e867b().op_arrow(), isolate, key);
    if entry.is_not_found() {
        return table;
    }
    OrderedNameDictionary::DeleteEntry(isolate, table, entry)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetInsertion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetInsertion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetInsertion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetInsertion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetInsertion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetInsertion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedHashSetInsertion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashSetInsertion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashSetInsertion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashSetInsertion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashSetInsertion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        // Add existing key.
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<String_>(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<String_>(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        set =
            SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Symbol>(key3)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        set =
            SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Symbol>(key3)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        let key4 = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 42.0),
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(set.internal_op_arrow_const_e867b().op_arrow(), isolate, key4),
            V8_Fatal,
            c"!set->HasKey(isolate, key4)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, key4).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(set.internal_op_arrow_const_e867b().op_arrow(), isolate, key4),
            V8_Fatal,
            c"set->HasKey(isolate, key4)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, key4).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(set.internal_op_arrow_const_e867b().op_arrow(), isolate, key4),
            V8_Fatal,
            c"set->HasKey(isolate, key4)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_104b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_104b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashSetInsertion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_SmallOrderedHashSetInsertion_Test>::internal_new_56eb7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapInsertion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapInsertion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapInsertion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapInsertion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapInsertion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapInsertion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedHashMapInsertion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashMapInsertion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashMapInsertion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashMapInsertion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashMapInsertion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        // Add existing key.
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<String_>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<String_>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Symbol>(key3),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Symbol>(key3),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        let key4 = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 42.0),
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(map.internal_op_arrow_const_e867b().op_arrow(), isolate, key4),
            V8_Fatal,
            c"!map->HasKey(isolate, key4)"
        );
        map = SmallOrderedHashMap::Add(isolate, map, key4, DirectHandle::<Object>::new_T_669::<String_>(value))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(map.internal_op_arrow_const_e867b().op_arrow(), isolate, key4),
            V8_Fatal,
            c"map->HasKey(isolate, key4)"
        );
        map = SmallOrderedHashMap::Add(isolate, map, key4, DirectHandle::<Object>::new_T_669::<String_>(value))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(map.internal_op_arrow_const_e867b().op_arrow(), isolate, key4),
            V8_Fatal,
            c"map->HasKey(isolate, key4)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be37);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_be37::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashMapInsertion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_SmallOrderedHashMapInsertion_Test>::internal_new_949fa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        let key1 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<JSObject>(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key1),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key2),
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<JSObject>(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f97);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                261,
            ),
            unique_ptr_3f97::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test,
                >::internal_new_fc4aa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let value = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        let key1 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<JSObject>(key1),
            DirectHandle::<Object>::new_T_669::<JSObject>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key1),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key2),
        );
        rt::check!(
            !Object::SameValue(
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!Object::SameValue(*key1, *key2)"
        );
        let hash1 =
            Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base));
        let hash2 =
            Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base));
        let _cmp = CmpEQImpl_5af9(hash1, hash2);
        rt::check!(_cmp, V8_Fatal, c"hash1 == hash2");
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<JSObject>(key2),
            DirectHandle::<Object>::new_T_669::<JSObject>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aed7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                285,
            ),
            unique_ptr_aed7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test,
                >::internal_new_7ae9e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetGrow_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetGrow_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetGrow_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetGrow_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetGrow_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetGrow_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetGrow_Test),
    pub Setup:
        unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetGrow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashSetGrow_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashSetGrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashSetGrow_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashSetGrow_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashSetGrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashSetGrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashSetGrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetGrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        let mut keys = vector_Handle_Object::new();
        let _keys = rt::guard(&raw mut keys);
        for i in 0..254i32 {
            let key = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            vector_Handle_Object::__Cr_push_back_T_780bf(&raw mut keys, Handle::<Object>::new_T_172::<Smi>(key));
        }
        for i in 0..4usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        for i in 0..4usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        for i in 4..8usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        for i in 0..8usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            8,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        for i in 8..16usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        for i in 0..16usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            16,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"16 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            8,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        for i in 16..32usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        for i in 0..32usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            32,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            16,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"16 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        for i in 32..64usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        for i in 0..64usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            64,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            32,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        for i in 64..128usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        for i in 0..128usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            128,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"128 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            64,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        for i in 128..254usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        for i in 0..254usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            254,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"254 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            127,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"127 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
    }
}

pub static OrderedHashTableTest_SmallOrderedHashSetGrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashSetGrow_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashSetGrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f18);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                315,
            ),
            unique_ptr_1f18::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashSetGrow_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_SmallOrderedHashSetGrow_Test>::internal_new_fc967(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetGrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapGrow_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapGrow_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapGrow_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapGrow_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapGrow_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapGrow_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapGrow_Test),
    pub Setup:
        unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapGrow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashMapGrow_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashMapGrow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashMapGrow_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashMapGrow_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashMapGrow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashMapGrow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashMapGrow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapGrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let mut keys = vector_Handle_Object::new();
        let _keys = rt::guard(&raw mut keys);
        for i in 0..254i32 {
            let key = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            vector_Handle_Object::__Cr_push_back_T_780bf(&raw mut keys, Handle::<Object>::new_T_172::<Smi>(key));
        }
        for i in 0..4usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        for i in 0..4usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        for i in 4..8usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        for i in 0..8usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            8,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        for i in 8..16usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        for i in 0..16usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            16,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"16 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            8,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        for i in 16..32usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        for i in 0..32usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            32,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            16,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"16 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        for i in 32..64usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        for i in 0..64usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            64,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            32,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        for i in 64..128usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        for i in 0..128usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            128,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"128 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            64,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        for i in 128..254usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        for i in 0..254usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    DirectHandle::<Object>::internal_new_T_674_f08ef(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            254,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"254 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            127,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"127 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
    }
}

pub static OrderedHashTableTest_SmallOrderedHashMapGrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashMapGrow_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashMapGrow_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d799);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    433,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                433,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                433,
            ),
            unique_ptr_d799::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashMapGrow_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_SmallOrderedHashMapGrow_Test>::internal_new_8a94a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapGrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashTableInsertion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashTableInsertion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashTableInsertion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashTableInsertion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashTableInsertion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashTableInsertion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashTableInsertion_Test),
    pub Setup:
        unsafe fn(*mut OrderedHashTableTest_OrderedHashTableInsertion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashTableInsertion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashTableInsertion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashTableInsertion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashTableInsertion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashTableInsertion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashTableInsertion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashTableInsertion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashTableInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::NewOrderedHashMap(factory);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        // Add existing key.
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"bar".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<String_>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<String_>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        let key3 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Symbol>(key3),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Symbol>(key3),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        let key4 = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(factory as *mut FactoryBase<Factory>, 42.0),
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(isolate, map.internal_op_deref_const_a21ff(), key4.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
        map = OrderedHashMap::Add(isolate, map, key4, DirectHandle::<Object>::new_T_669::<String_>(value))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(isolate, map.internal_op_deref_const_a21ff(), key4.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
        map = OrderedHashMap::Add(isolate, map, key4, DirectHandle::<Object>::new_T_669::<String_>(value))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(isolate, map.internal_op_deref_const_a21ff(), key4.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashTableInsertion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashTableInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashTableInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76db);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashTableInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    558,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                558,
            ),
            unique_ptr_76db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedHashTableInsertion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedHashTableInsertion_Test>::internal_new_c49c6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashTableInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::NewOrderedHashMap(factory);
        let key1 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        let value = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<JSObject>(key1),
            DirectHandle::<Object>::new_T_669::<JSObject>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key1),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key2),
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<JSObject>(key2),
            DirectHandle::<Object>::new_T_669::<JSObject>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12c4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    641,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                641,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                641,
            ),
            unique_ptr_12c4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test,
                >::internal_new_3a87e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDeletion_Test),
    pub Setup:
        unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDeletion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashMapDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashMapDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashMapDeletion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashMapDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashMapDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashMapDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashMapDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"bar".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let mut map = Factory::NewOrderedHashMap(factory);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::Delete::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        // Delete single existing key
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::Delete::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<String_>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        let key3 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Symbol>(key3),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        // Delete multiple existing keys
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::Delete::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::Delete::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::Delete::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::Delete(isolate, *map, *key3)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        // Delete non existent key from non new hash table
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::Delete::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::Delete(isolate, *map, *key3)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        // Delete non existent key from non empty hash table
        map = OrderedHashTable::<OrderedHashMap, 2>::Shrink_Handle(isolate, map);
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::Delete::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashMapDeletion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashMapDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashMapDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f93);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    666,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                666,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                666,
            ),
            unique_ptr_9f93::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedHashMapDeletion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedHashMapDeletion_Test>::internal_new_c07d2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedHashMapDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashMapDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashMapDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashMapDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashMapDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"bar".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !SmallOrderedHashMap::Delete(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        // Delete single existing key
        rt::check!(
            SmallOrderedHashMap::Delete(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<String_>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Symbol>(key3),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        // Delete multiple existing keys
        rt::check!(
            SmallOrderedHashMap::Delete(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::Delete(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::Delete(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"SmallOrderedHashMap::Delete(isolate, *map, *key3)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        // Delete non existent key from non new hash table
        rt::check!(
            !SmallOrderedHashMap::Delete(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key3)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        // Delete non existent key from non empty hash table
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        rt::check!(
            !SmallOrderedHashMap::Delete(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6db7_d6db7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    788,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                788,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                788,
            ),
            __Cr_unique_ptr_6db7_d6db7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashMapDeletion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_SmallOrderedHashMapDeletion_Test>::internal_new_4de9e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::NewOrderedHashMap(factory);
        let key1 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        let value = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<JSObject>(key1),
            DirectHandle::<Object>::new_T_669::<JSObject>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key1),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key2),
        );
        // We shouldn't be able to delete the key!
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::Delete::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a98c_3a98c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    909,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                909,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                909,
            ),
            __Cr_unique_ptr_a98c_3a98c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test,
                >::internal_new_fb629());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let key1 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        let value = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<JSObject>(key1),
            DirectHandle::<Object>::new_T_669::<JSObject>(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key1),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key2),
        );
        // We shouldn't be able to delete the key!
        rt::check!(
            !SmallOrderedHashMap::Delete(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashMap>(map));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfBuckets_const_06f7f(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfElements_const_3321b(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_NumberOfDeletedElements_const_2bb3c(
                map.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_65f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    937,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                937,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                937,
            ),
            unique_ptr_65f0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test,
                >::internal_new_d83a6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDeletion_Test),
    pub Setup:
        unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDeletion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashSetDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashSetDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashSetDeletion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashSetDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashSetDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashSetDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashSetDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashSetDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = Factory::NewOrderedHashSet(factory);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::Delete::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        set =
            OrderedHashSet::Add_Handle(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        // Delete single existing key
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::Delete::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        set =
            OrderedHashSet::Add_Handle(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let key2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle::<Object>::new_T_669::<String_>(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        let key3 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle::<Object>::new_T_669::<Symbol>(key3))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        // Delete multiple existing keys
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::Delete::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::Delete::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::Delete::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::Delete(isolate, *set, *key3)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        // Delete non existent key from non new hash table
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::Delete::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::Delete(isolate, *set, *key3)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        // Delete non existent key from non empty hash table
        set = OrderedHashTable::<OrderedHashSet, 1>::Shrink_Handle_Handle_OrderedHashSet(isolate, set);
        set =
            OrderedHashSet::Add_Handle(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::Delete::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashSetDeletion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashSetDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashSetDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d1c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashSetDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    965,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                965,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                965,
            ),
            unique_ptr_6d1c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedHashSetDeletion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedHashSetDeletion_Test>::internal_new_77509(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashSetDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedHashSetDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashSetDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashSetDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashSetDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashSetDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !SmallOrderedHashSet::Delete(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        // Delete single existing key
        rt::check!(
            SmallOrderedHashSet::Delete(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                factory as *mut FactoryBase<Factory>,
                c"foo".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<String_>(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        set =
            SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Symbol>(key3)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        // Delete multiple existing keys
        rt::check!(
            SmallOrderedHashSet::Delete(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::Delete(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            3,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::Delete(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"SmallOrderedHashSet::Delete(isolate, *set, *key3)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        // Delete non existent key from non new hash table
        rt::check!(
            !SmallOrderedHashSet::Delete(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key3)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        // Delete non existent key from non empty hash table
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        rt::check!(
            !SmallOrderedHashSet::Delete(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Smi>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<String_>(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<Symbol>(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d66);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1085,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1085,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1085,
            ),
            unique_ptr_0d66::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashSetDeletion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_SmallOrderedHashSetDeletion_Test>::internal_new_bd855(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = Factory::NewOrderedHashSet(factory);
        let key1 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle::<Object>::new_T_669::<JSObject>(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let key2 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key1),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key2),
        );
        // We shouldn't be able to delete the key!
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::Delete::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9459);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashSetDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1204,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1204,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1204,
            ),
            unique_ptr_9459::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test,
                >::internal_new_504f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        let key1 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle::<Object>::new_T_669::<JSObject>(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key1),
            DirectHandle::<JSReceiver>::new_T_669::<JSObject>(key2),
        );
        // We shouldn't be able to delete the key!
        rt::check!(
            !SmallOrderedHashSet::Delete(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedHashSet>(set));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfBuckets_const_6c81c(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfElements_const_f1675(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_NumberOfDeletedElements_const_06b4b(
                set.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                DirectHandle::<Object>::new_T_669::<JSObject>(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e5c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1231,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1231,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1231,
            ),
            unique_ptr_5e5c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test,
                >::internal_new_4c9b6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_Allocate_Isolate_ptr_i32_c8459(
                isolate, 4,
            )
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
        // Add a new key.
        let key1 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(!OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"!OrderedHashSetHandler::HasKey(isolate, set, key1)");
        set = OrderedHashSetHandler::Add(isolate, set, DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashSetHandler::HasKey(isolate, set, key1)");
        // Add existing key.
        set = OrderedHashSetHandler::Add(isolate, set, DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashSetHandler::HasKey(isolate, set, key1)");
        rt::check!(
            SmallOrderedHashSet::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set)),
            V8_Fatal,
            c"SmallOrderedHashSet::Is(set)"
        );
        for i in 0..1024i32 {
            let key_i = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            set = OrderedHashSetHandler::Add(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key_i))
                .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
            let mut j: i32 = 0;
            while j <= i {
                let key_j = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(j), isolate);
                rt::check!(OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key_j)), V8_Fatal, c"OrderedHashSetHandler::HasKey(isolate, set, key_j)");
                j = j.wrapping_add(1);
            }
        }
        rt::check!(
            OrderedHashSet::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set)),
            V8_Fatal,
            c"OrderedHashSet::Is(set)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f127);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashSetHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1258,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1258,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1258,
            ),
            unique_ptr_f127::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test>::internal_new_d74b5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_Allocate_Isolate_ptr_i32_b021e(
                isolate, 4,
            )
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
        // Add a new key.
        let key1 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(!OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"!OrderedHashMapHandler::HasKey(isolate, map, key1)");
        map = OrderedHashMapHandler::Add(
            isolate,
            map,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashMapHandler::HasKey(isolate, map, key1)");
        // Add existing key.
        map = OrderedHashMapHandler::Add(
            isolate,
            map,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashMapHandler::HasKey(isolate, map, key1)");
        rt::check!(
            SmallOrderedHashMap::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map)),
            V8_Fatal,
            c"SmallOrderedHashMap::Is(map)"
        );
        for i in 0..1024i32 {
            let key_i = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            let value_i = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            map = OrderedHashMapHandler::Add(
                isolate,
                map,
                DirectHandle::<Object>::new_T_669::<Smi>(key_i),
                DirectHandle::<Object>::new_T_669::<Smi>(value_i),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
            let mut j: i32 = 0;
            while j <= i {
                let key_j = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(j), isolate);
                rt::check!(OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key_j)), V8_Fatal, c"OrderedHashMapHandler::HasKey(isolate, map, key_j)");
                j = j.wrapping_add(1);
            }
        }
        rt::check!(
            OrderedHashMap::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map)),
            V8_Fatal,
            c"OrderedHashMap::Is(map)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b69d_6b69d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1291,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1291,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1291,
            ),
            __Cr_unique_ptr_b69d_6b69d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test>::internal_new_ab804(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_Allocate_Isolate_ptr_i32_c8459(
                isolate, 4,
            )
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
        // Add a new key.
        let key1 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(!OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"!OrderedHashSetHandler::HasKey(isolate, set, key1)");
        set = OrderedHashSetHandler::Add(isolate, set, DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashSetHandler::HasKey(isolate, set, key1)");
        // Add existing key.
        set = OrderedHashSetHandler::Add(isolate, set, DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashSetHandler::HasKey(isolate, set, key1)");
        rt::check!(
            SmallOrderedHashSet::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set)),
            V8_Fatal,
            c"SmallOrderedHashSet::Is(set)"
        );
        // Remove a non-existing key.
        let key2 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
        OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_e94a9(isolate, set, DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key2));
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashSetHandler::HasKey(isolate, set, key1)");
        rt::check!(!OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key2)), V8_Fatal, c"!OrderedHashSetHandler::HasKey(isolate, set, key2)");
        rt::check!(
            SmallOrderedHashSet::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set)),
            V8_Fatal,
            c"SmallOrderedHashSet::Is(set)"
        );
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_e94a9(isolate, set, DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1));
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set));
        rt::check!(!OrderedHashTableHandler::<SmallOrderedHashSet, OrderedHashSet>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(isolate, set, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"!OrderedHashSetHandler::HasKey(isolate, set, key1)");
        rt::check!(
            SmallOrderedHashSet::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(set)),
            V8_Fatal,
            c"SmallOrderedHashSet::Is(set)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4357_a4357);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashSetHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1329,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1329,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1329,
            ),
            __Cr_unique_ptr_4357_a4357::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test>::internal_new_b144f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_Allocate_Isolate_ptr_i32_b021e(
                isolate, 4,
            )
            .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
        // Add a new key.
        let key1 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(!OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"!OrderedHashMapHandler::HasKey(isolate, map, key1)");
        map = OrderedHashMapHandler::Add(
            isolate,
            map,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashMapHandler::HasKey(isolate, map, key1)");
        // Add existing key.
        map = OrderedHashMapHandler::Add(
            isolate,
            map,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashMapHandler::HasKey(isolate, map, key1)");
        rt::check!(
            SmallOrderedHashMap::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map)),
            V8_Fatal,
            c"SmallOrderedHashMap::Is(map)"
        );
        // Remove a non-existing key.
        let key2 = Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
        OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_4652b(isolate, map, DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key2));
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
        rt::check!(OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"OrderedHashMapHandler::HasKey(isolate, map, key1)");
        rt::check!(!OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key2)), V8_Fatal, c"!OrderedHashMapHandler::HasKey(isolate, map, key2)");
        rt::check!(
            SmallOrderedHashMap::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map)),
            V8_Fatal,
            c"SmallOrderedHashMap::Is(map)"
        );
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_4652b(isolate, map, DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(key1));
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map));
        rt::check!(!OrderedHashTableHandler::<SmallOrderedHashMap, OrderedHashMap>::internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(isolate, map, Handle::<Object>::new_T_172::<Smi>(key1)), V8_Fatal, c"!OrderedHashMapHandler::HasKey(isolate, map, key1)");
        rt::check!(
            SmallOrderedHashMap::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(map)),
            V8_Fatal,
            c"SmallOrderedHashMap::Is(map)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_35cf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1365,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1365,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1365,
            ),
            unique_ptr_35cf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test>::internal_new_3cc4d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryInsertion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryInsertion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryInsertion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryInsertion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryInsertion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryInsertion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionaryInsertion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionaryInsertion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionaryInsertion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionaryInsertion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionaryInsertion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f3a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1404,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1404,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1404,
            ),
            unique_ptr_0f3a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionaryInsertion_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedNameDictionaryInsertion_Test>::internal_new_047f2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let mut entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
        );
        let _cmp = CmpEQImpl_0611(entry, InternalIndex::new(0));
        rt::check!(_cmp, V8_Fatal, c"entry == InternalIndex(0)");
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
        );
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let _cmp = CmpEQImpl_0611(entry, InternalIndex::new(0));
        rt::check!(_cmp, V8_Fatal, c"entry == InternalIndex(0)");
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
        );
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let _cmp = CmpEQImpl_0611(entry, InternalIndex::new(1));
        rt::check!(_cmp, V8_Fatal, c"entry == InternalIndex(1)");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e90d_8e90d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryFindEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1438,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1438,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1438,
            ),
            __Cr_unique_ptr_e90d_8e90d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test>::internal_new_f2d4e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
        );
        let mut found = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            OrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"baz".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        OrderedNameDictionary::ValueAtPut(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(other_value.internal_op_deref_const_6bcd5().base.base),
        );
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
        );
        found = direct_handle_Object(
            OrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            other_value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
        );
        found = direct_handle_Object(
            OrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            other_value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
        );
        found = direct_handle_Object(
            OrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        OrderedNameDictionary::ValueAtPut(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(other_value.internal_op_deref_const_6bcd5().base.base),
        );
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
        );
        found = direct_handle_Object(
            OrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            other_value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d92f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryValueAtAndValueAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1478,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1478,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1478,
            ),
            unique_ptr_d92f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test,
                >::internal_new_f9007());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
        );
        let mut found = OrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() == found.AsSmi()");
        let other = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            READ_ONLY,
            property_cell_type::kNoCell,
            0,
        );
        OrderedNameDictionary::DetailsAtPut(dict.internal_op_arrow_const_e867b().op_arrow(), entry, other);
        found = OrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
        );
        found = OrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
        );
        OrderedNameDictionary::DetailsAtPut(dict.internal_op_arrow_const_e867b().op_arrow(), entry, other);
        found = OrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ca58_dca58);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryDetailsAtAndDetailsAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1539,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1539,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1539,
            ),
            __Cr_unique_ptr_ca58_dca58::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test,
                >::internal_new_d07bb());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key1).is_not_found()");
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key2).is_not_found()");
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a64);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1596,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1596,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1596,
            ),
            unique_ptr_2a64::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test,
                >::internal_new_19eb1());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        rt::local!(buf, [i8; 10]);
        for i in 0..SmallOrderedHashTable::kMaxCapacity {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            let key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<String_>(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SmallOrderedHashTable::kMaxCapacity / SmallOrderedHashTable::kLoadFactor,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"SmallOrderedNameDictionary::kMaxCapacity / SmallOrderedNameDictionary::kLoadFactor == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SmallOrderedHashTable::kMaxCapacity,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"SmallOrderedNameDictionary::kMaxCapacity == dict->NumberOfElements()");
        // This should overflow and fail.
        rt::check!(
            SmallOrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle::<Name>::new_T_669::<String_>(value),
                DirectHandle::<Object>::new_T_669::<String_>(value),
                details
            )
            .base
            .is_null(),
            V8_Fatal,
            c"SmallOrderedNameDictionary::Add(isolate, dict, value, value, details) .is_null()"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7df4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryInsertionMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1629,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1629,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1629,
            ),
            unique_ptr_7df4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test,
                >::internal_new_ea7e6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key1).is_not_found()");
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            );
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key2).is_not_found()");
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d8d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryFindEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1657,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1657,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1657,
            ),
            unique_ptr_2d8d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test,
                >::internal_new_a7002());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key1).is_not_found()");
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            );
        let mut found = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            SmallOrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"baz".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        SmallOrderedNameDictionary::ValueAtPut(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(other_value.internal_op_deref_const_6bcd5().base.base),
        );
        entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            );
        found = direct_handle_Object(
            SmallOrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            other_value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key2).is_not_found()");
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            );
        found = direct_handle_Object(
            SmallOrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            other_value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            );
        found = direct_handle_Object(
            SmallOrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        SmallOrderedNameDictionary::ValueAtPut(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(other_value.internal_op_deref_const_6bcd5().base.base),
        );
        entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            );
        found = direct_handle_Object(
            SmallOrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            other_value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_665f_c665f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryValueAtAndValueAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1695,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1695,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1695,
            ),
            __Cr_unique_ptr_665f_c665f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test,
                >::internal_new_7705c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key1).is_not_found()");
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            );
        let mut found = SmallOrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() == found.AsSmi()");
        let other = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            READ_ONLY,
            property_cell_type::kNoCell,
            0,
        );
        SmallOrderedNameDictionary::DetailsAtPut(dict.internal_op_arrow_const_e867b().op_arrow(), entry, other);
        found = SmallOrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
        let key2 = DirectHandle::<Symbol>::internal_new_T_674_f08ef(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key2).is_not_found()");
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<Symbol>(key2),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base),
            );
        found = SmallOrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
        entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_6bcd5().base.base),
            );
        SmallOrderedNameDictionary::DetailsAtPut(dict.internal_op_arrow_const_e867b().op_arrow(), entry, other);
        found = SmallOrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5715);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1757,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1757,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1757,
            ),
            unique_ptr_5715::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test,
                >::internal_new_1c38f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            PropertyArray::kNoHashSentinel,
            SmallOrderedNameDictionary::Hash(dict.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyArray::kNoHashSentinel == dict->Hash()");
        SmallOrderedNameDictionary::SetHash(dict.internal_op_arrow_const_e867b().op_arrow(), 100);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            100,
            SmallOrderedNameDictionary::Hash(dict.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"100 == dict->Hash()");
        rt::local!(buf, [i8; 10]);
        for i in 0..SmallOrderedHashTable::kMaxCapacity {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            let key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<String_>(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                100,
                SmallOrderedNameDictionary::Hash(dict.internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"100 == dict->Hash()");
        }
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8859);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionarySetAndMigrateHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1814,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1814,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1814,
            ),
            unique_ptr_8859::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test,
                >::internal_new_db7fc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            PropertyArray::kNoHashSentinel,
            OrderedNameDictionary::Hash(dict.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyArray::kNoHashSentinel == dict->Hash()");
        OrderedNameDictionary::SetHash(dict.internal_op_arrow_const_e867b().op_arrow(), 100);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            100,
            OrderedNameDictionary::Hash(dict.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"100 == dict->Hash()");
        rt::local!(buf, [i8; 10]);
        let mut i: i32 = 0;
        while i <= 1024 {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            let key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = OrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<String_>(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                100,
                OrderedNameDictionary::Hash(dict.internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"100 == dict->Hash()");
            i = i.wrapping_add(1);
        }
    }
}

pub static OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0ad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionarySetAndMigrateHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1838,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1838,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1838,
            ),
            unique_ptr_a0ad::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test,
                >::internal_new_ce665());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut table = OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::internal_Allocate_Isolate_ptr_i32_c1ae2(isolate, 4).ToHandleChecked();
        rt::check!(
            IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsSmallOrderedNameDictionary(*table)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table));
        // Add a new key.
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let mut key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        table = OrderedNameDictionaryHandler::Add(
            isolate,
            table,
            DirectHandle::<Name>::new_T_669::<String_>(key),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table));
        rt::check!(
            IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsSmallOrderedNameDictionary(*table)"
        );
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.internal_op_deref_const_34859(),
                <internal_Tagged_c3d49<Name>>::internal_new_T_768_2b277::<String_>(key.internal_op_deref_const_6bcd5())
            )
            .is_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        rt::local!(buf, [i8; 10]);
        for i in 0..1024i32 {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            table = OrderedNameDictionaryHandler::Add(
                isolate,
                table,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<String_>(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table));
            let mut j: i32 = 0;
            while j <= i {
                let _cmp = CmpLTImpl_i32_i32(
                    0,
                    rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(j)),
                );
                rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", j)");
                let key_j = DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
                ));
                rt::check!(
                    OrderedNameDictionaryHandler::FindEntry(
                        isolate,
                        table.internal_op_deref_const_34859(),
                        key_j.internal_op_deref_const_6bcd5()
                    )
                    .is_found(),
                    V8_Fatal,
                    c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key_j) .is_found()"
                );
                j = j.wrapping_add(1);
            }
            for j in i.wrapping_add(1)..1024 {
                let _cmp = CmpLTImpl_i32_i32(
                    0,
                    rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(j)),
                );
                rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", j)");
                let key_j = DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::InternalizeUtf8String(
                    Isolate::factory(isolate),
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
                ));
                rt::check!(
                    OrderedNameDictionaryHandler::FindEntry(
                        isolate,
                        table.internal_op_deref_const_34859(),
                        key_j.internal_op_deref_const_6bcd5()
                    )
                    .is_not_found(),
                    V8_Fatal,
                    c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key_j) .is_not_found()"
                );
            }
        }
        rt::check!(
            IsOrderedNameDictionary(table.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsOrderedNameDictionary(*table)"
        );
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1861,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1861,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1861,
            ),
            unique_ptr_57d8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test,
                >::internal_new_fe295());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut table = OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::internal_Allocate_Isolate_ptr_i32_c1ae2(isolate, 4).ToHandleChecked();
        rt::check!(
            IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsSmallOrderedNameDictionary(*table)"
        );
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table));
        // Add a new key.
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let key2 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo2".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        table = OrderedNameDictionaryHandler::Add(
            isolate,
            table,
            DirectHandle::<Name>::new_T_669::<String_>(key),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table));
        rt::check!(
            IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsSmallOrderedNameDictionary(*table)"
        );
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.internal_op_deref_const_34859(),
                <internal_Tagged_c3d49<Name>>::internal_new_T_768_2b277::<String_>(key.internal_op_deref_const_6bcd5())
            )
            .is_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        // Remove a non-existing key.
        OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_4bb19(isolate, table, DirectHandle::<Object>::new_T_669::<String_>(key2));
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table));
        rt::check!(
            IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsSmallOrderedNameDictionary(*table)"
        );
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.internal_op_deref_const_34859(),
                <internal_Tagged_c3d49<Name>>::internal_new_T_768_2b277::<String_>(
                    key2.internal_op_deref_const_6bcd5()
                )
            )
            .is_not_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key2) .is_not_found()"
        );
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.internal_op_deref_const_34859(),
                <internal_Tagged_c3d49<Name>>::internal_new_T_768_2b277::<String_>(key.internal_op_deref_const_6bcd5())
            )
            .is_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        // Remove an existing key.
        OrderedHashTableHandler::<SmallOrderedNameDictionary, OrderedNameDictionary>::internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_4bb19(isolate, table, DirectHandle::<Object>::new_T_669::<String_>(key));
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table));
        rt::check!(
            IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsSmallOrderedNameDictionary(*table)"
        );
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.internal_op_deref_const_34859(),
                <internal_Tagged_c3d49<Name>>::internal_new_T_768_2b277::<String_>(key.internal_op_deref_const_6bcd5())
            )
            .is_not_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_not_found()"
        );
        rt::check!(
            IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()),
            V8_Fatal,
            c"IsSmallOrderedNameDictionary(*table)"
        );
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_349e_4349e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1911,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1911,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1911,
            ),
            __Cr_unique_ptr_349e_4349e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test,
                >::internal_new_cb998());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionarySetEntry_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetEntry_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetEntry_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetEntry_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetEntry_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionarySetEntry_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionarySetEntry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionarySetEntry_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionarySetEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionarySetEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionarySetEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfDeletedElements::<
                { OrderedNameDictionary::kPrefixSize },
            >(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        let key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let mut entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        let mut found = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            OrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"baz".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let other_details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            READ_ONLY,
            property_cell_type::kNoCell,
            0,
        );
        OrderedNameDictionary::SetEntry(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            Tagged_Object::new_TaggedImpl_1_usize(other_value.internal_op_deref_const_6bcd5().base.base),
            other_details,
        );
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        found = direct_handle_Object(
            OrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            other_value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        found = direct_handle_Object(
            OrderedHashTable::<OrderedNameDictionary, 3>::KeyAt::<
                { OrderedNameDictionary::kPrefixSize },
                { OrderedHashTable::<OrderedNameDictionary, 3>::internal_kEntrySize_140aa },
            >(
                dict.internal_op_arrow_const_e867b().op_arrow() as *mut OrderedHashTable<OrderedNameDictionary, 3>,
                entry,
            ),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            key.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *key");
        let found_details = OrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(found_details.AsSmi(), other_details.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"found_details.AsSmi() == other_details.AsSmi()");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_51f7_b51f7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionarySetEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1953,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1953,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1953,
            ),
            __Cr_unique_ptr_51f7_b51f7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionarySetEntry_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_OrderedNameDictionarySetEntry_Test>::internal_new_a0b1a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionarySetEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key).is_not_found()");
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfDeletedElements_const_ef9a9(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        let mut entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        let mut found = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            SmallOrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"baz".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let other_details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            READ_ONLY,
            property_cell_type::kNoCell,
            0,
        );
        SmallOrderedNameDictionary::SetEntry(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            Tagged_Object::new_TaggedImpl_1_usize(other_value.internal_op_deref_const_6bcd5().base.base),
            other_details,
        );
        entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        found = direct_handle_Object(
            SmallOrderedNameDictionary::ValueAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            other_value.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        found = direct_handle_Object(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::KeyAt::<
                { SmallOrderedNameDictionary::kKeyIndex },
                { SmallOrderedNameDictionary::kEntrySize },
                { SmallOrderedNameDictionary::kPrefixSize },
            >(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                entry,
            ),
            isolate,
        );
        let _cmp = base_CmpEQImpl_Tagged_Object_ref_T_424_497c1::<String_>(
            found.internal_op_deref_const_1a7e3(),
            key.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*found == *key");
        let found_details =
            SmallOrderedNameDictionary::DetailsAt(dict.internal_op_arrow_const_e867b().op_arrow(), entry);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(found_details.AsSmi(), other_details.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"found_details.AsSmi() == other_details.AsSmi()");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50b0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionarySetEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1997,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1997,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1997,
            ),
            unique_ptr_50b0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test,
                >::internal_new_a559d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_vtable {
        destroy: OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict = OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let mut key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfDeletedElements::<
                { OrderedNameDictionary::kPrefixSize },
            >(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        let mut entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        dict = OrderedNameDictionary::DeleteEntry(isolate, dict, entry);
        entry = OrderedNameDictionary::FindEntry::<Isolate>(
            dict.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
        );
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        rt::local!(buf, [i8; 10]);
        // Make sure we grow at least once.
        let _cmp =
            CmpLTImpl_i32_i32(OrderedNameDictionaryHandler::Capacity(dict.internal_op_deref_const_a21ff().base), 100);
        rt::check!(_cmp, V8_Fatal, c"OrderedNameDictionaryHandler::Capacity(*dict) < 100");
        for i in 0..100i32 {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = OrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<String_>(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            100,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"100 == dict->NumberOfElements()");
        // Initial dictionary has grown.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfDeletedElements::<
                { OrderedNameDictionary::kPrefixSize },
            >(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        for i in 0..100i32 {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            entry = OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            );
            dict = OrderedNameDictionary::DeleteEntry(isolate, dict, entry);
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(dict));
            entry = OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            );
            rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        // Dictionary shrunk again.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfDeletedElements::<
                { OrderedNameDictionary::kPrefixSize },
            >(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_18ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryDeleteEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2040,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2040,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2040,
            ),
            unique_ptr_18ff::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test,
                >::internal_new_c0f68());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_vtable {
        destroy: OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let mut key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let value = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"bar".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        rt::check!(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base)).is_not_found(), V8_Fatal, c"dict->FindEntry(isolate, *key).is_not_found()");
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key),
            DirectHandle::<Object>::new_T_669::<String_>(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfBuckets_const_7c365(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfDeletedElements_const_ef9a9(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        let mut entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        dict = SmallOrderedNameDictionary::DeleteEntry(isolate, dict, entry);
        entry =
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            );
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        rt::local!(buf, [i8; 10]);
        // Make sure we grow at least once.
        let _cmp = CmpLTImpl_i32_i32(
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_Capacity_const_55fd3(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
            SmallOrderedHashTable::kMaxCapacity,
        );
        rt::check!(_cmp, V8_Fatal, c"dict->Capacity() < SmallOrderedNameDictionary::kMaxCapacity");
        for i in 0..SmallOrderedHashTable::kMaxCapacity {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle::<Name>::new_T_669::<String_>(key),
                DirectHandle::<Object>::new_T_669::<String_>(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            SmallOrderedHashTable::kMaxCapacity,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"SmallOrderedNameDictionary::kMaxCapacity == dict->NumberOfElements()");
        // Dictionary has grown.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfDeletedElements_const_ef9a9(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        for i in 0..SmallOrderedHashTable::kMaxCapacity {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                factory,
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base));
            dict = SmallOrderedNameDictionary::DeleteEntry(isolate, dict, entry);
            Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(dict));
            entry = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(dict.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base));
            rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        // Dictionary shrunk.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfDeletedElements_const_ef9a9(
                dict.internal_op_arrow_const_e867b().op_arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ff2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryDeleteEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2101,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2101,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2101,
            ),
            unique_ptr_1ff2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test>,
                >(TestFactoryImpl::<
                    OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test,
                >::internal_new_2ba2f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn TestEmptyOrderedHashTable_OrderedHashMap(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle<OrderedHashMap>,
) {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfElements()");
    let details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let key1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key1".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value1".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    table = Add_OrderedHashMap(isolate, table, key1, value1, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
    rt::check!(
        HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key2".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value2 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value2".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key2)"
    );
    table = Add_OrderedHashMap(isolate, table, key2, value2, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == table->NumberOfElements()");
    rt::check!(
        HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key3".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value3 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value3".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key3)"
    );
    table = Add_OrderedHashMap(isolate, table, key3, value3, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    rt::check!(
        HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    rt::check!(
        HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key4".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value4 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value4".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Delete::<
        OrderedHashMap,
        2,
        { OrderedHashMap::kPrefixSize },
        { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
        { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
    >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base));
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Add_OrderedHashMap(isolate, table, key4, value4, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    rt::check!(
        HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    table = Delete::<
        OrderedHashMap,
        2,
        { OrderedHashMap::kPrefixSize },
        { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
        { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
    >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base));
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashMap>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        OrderedHashTable::<OrderedHashMap, 2>::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey::<
            OrderedHashMap,
            2,
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
}

pub unsafe fn TestEmptyOrderedHashTable_OrderedHashSet(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle<OrderedHashSet>,
) {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfElements()");
    let details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let key1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key1".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value1".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    table = Add_OrderedHashSet(isolate, table, key1, value1, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
    rt::check!(
        HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key2".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value2 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value2".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key2)"
    );
    table = Add_OrderedHashSet(isolate, table, key2, value2, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == table->NumberOfElements()");
    rt::check!(
        HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key3".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value3 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value3".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key3)"
    );
    table = Add_OrderedHashSet(isolate, table, key3, value3, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    rt::check!(
        HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    rt::check!(
        HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key4".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value4 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value4".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Delete::<
        OrderedHashSet,
        1,
        { OrderedHashSet::kPrefixSize },
        { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
        { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
    >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base));
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Add_OrderedHashSet(isolate, table, key4, value4, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    rt::check!(
        HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    table = Delete::<
        OrderedHashSet,
        1,
        { OrderedHashSet::kPrefixSize },
        { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
        { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
    >(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base));
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedHashSet>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        OrderedHashTable::<OrderedHashSet, 1>::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey::<
            OrderedHashSet,
            1,
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(
            isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
}

pub unsafe fn TestEmptyOrderedHashTable_OrderedNameDictionary(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle<OrderedNameDictionary>,
) {
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfElements()");
    let details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let key1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key1".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value1".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    table = Add_OrderedNameDictionary(isolate, table, key1, value1, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
    rt::check!(
        HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key2".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value2 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value2".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key2)"
    );
    table = Add_OrderedNameDictionary(isolate, table, key2, value2, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == table->NumberOfElements()");
    rt::check!(
        HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key3".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value3 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value3".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key3)"
    );
    table = Add_OrderedNameDictionary(isolate, table, key3, value3, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    rt::check!(
        HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key2.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    rt::check!(
        HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key3.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"key4".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    );
    let value4 = Factory::InternalizeUtf8String(
        factory,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"value4".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    );
    rt::check!(
        !HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Delete_OrderedNameDictionary(
        isolate,
        table,
        Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base),
    );
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Add_OrderedNameDictionary(isolate, table, key4, value4, details);
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    rt::check!(
        HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    table = Delete_OrderedNameDictionary(
        isolate,
        table,
        Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base),
    );
    Verify(isolate, DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(table));
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        3,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey_Handle(
            isolate,
            table,
            Tagged_Object::new_TaggedImpl_1_usize(key4.internal_op_deref_const_a21ff().base.base)
        ),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedHashMap_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashMap_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashMap_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashMap_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashMap_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashMap_Test),
    pub Setup:
        unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashMap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_vtable {
        destroy: OrderedHashTableTest_ZeroSizeOrderedHashMap_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_ZeroSizeOrderedHashMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_ZeroSizeOrderedHashMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_ZeroSizeOrderedHashMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let empty = Handle::<OrderedHashMap>::internal_new_T_Isolate_ptr_8d6f3(
            <internal_Tagged_c3d49<OrderedHashMap>>::internal_new_T_768_ad19d::<OrderedHashMap>(
                ro_roots.empty_ordered_hash_map(),
            ),
            isolate,
        );
        let mut map = empty;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashTable::<OrderedHashMap, 2>::EnsureCapacityForAdding_Handle(isolate, map).ToHandleChecked();
        let _cmp = CmpLTImpl_i32_i32(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < map->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let mut map = empty;
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::FindEntry::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                map.internal_op_arrow_const_e867b().op_arrow() as *mut OrderedHashTable<OrderedHashMap, 2>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            )
            .is_not_found(),
            V8_Fatal,
            c"map->FindEntry(isolate, *key1).is_not_found()"
        );
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle::<Object>::new_T_669::<Smi>(key1),
            DirectHandle::<Object>::new_T_669::<Smi>(value1),
        )
        .ToHandleChecked();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashMap, 2>::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                map.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                isolate,
                map.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let mut map = empty;
        map = OrderedHashTable::<OrderedHashMap, 2>::Clear(isolate, map);
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashMap::Rehash_Handle(isolate, map).ToHandleChecked();
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashTable::<OrderedHashMap, 2>::Shrink_Handle(isolate, map);
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        OrderedHashTable::<OrderedHashMap, 2>::Delete::<
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(
            isolate,
            map.internal_op_deref_const_a21ff(),
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base),
        );
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
    }
}

pub static OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_test_info_() {
    *OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ccdd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroSizeOrderedHashMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2219,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2219,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2219,
            ),
            unique_ptr_ccdd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_ZeroSizeOrderedHashMap_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_ZeroSizeOrderedHashMap_Test>::internal_new_6ef98(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_ZeroSizeOrderedHashMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedHashSet_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashSet_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashSet_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashSet_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashSet_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashSet_Test),
    pub Setup:
        unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedHashSet_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_vtable {
        destroy: OrderedHashTableTest_ZeroSizeOrderedHashSet_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_ZeroSizeOrderedHashSet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_ZeroSizeOrderedHashSet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_ZeroSizeOrderedHashSet_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let key1 = DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        DirectHandle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let empty = Handle::<OrderedHashSet>::internal_new_T_Isolate_ptr_8d6f3(
            <internal_Tagged_c3d49<OrderedHashSet>>::internal_new_T_768_ad19d::<OrderedHashSet>(
                ro_roots.empty_ordered_hash_set(),
            ),
            isolate,
        );
        let mut set = empty;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        rt::check!(
            !OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashTable::<OrderedHashSet, 1>::EnsureCapacityForAdding_Handle_Handle_OrderedHashSet(isolate, set)
            .ToHandleChecked();
        let _cmp = CmpLTImpl_i32_i32(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < set->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let mut set = empty;
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::FindEntry::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                set.internal_op_arrow_const_e867b().op_arrow() as *mut OrderedHashTable<OrderedHashSet, 1>,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            )
            .is_not_found(),
            V8_Fatal,
            c"set->FindEntry(isolate, *key1).is_not_found()"
        );
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        set =
            OrderedHashSet::Add_Handle(isolate, set, DirectHandle::<Object>::new_T_669::<Smi>(key1)).ToHandleChecked();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedHashSet, 1>::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                set.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        rt::check!(
            OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                isolate,
                set.internal_op_deref_const_a21ff(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let mut set = empty;
        set = OrderedHashTable::<OrderedHashSet, 1>::Clear_Handle_OrderedHashSet(isolate, set);
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashSet::Rehash_Handle(isolate, set).ToHandleChecked();
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashTable::<OrderedHashSet, 1>::Shrink_Handle_Handle_OrderedHashSet(isolate, set);
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        OrderedHashTable::<OrderedHashSet, 1>::Delete::<
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(
            isolate,
            set.internal_op_deref_const_a21ff(),
            Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_d0b72().base),
        );
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
    }
}

pub static OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_test_info_() {
    *OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e7c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroSizeOrderedHashSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2293,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2293,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2293,
            ),
            unique_ptr_9e7c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_ZeroSizeOrderedHashSet_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_ZeroSizeOrderedHashSet_Test>::internal_new_17544(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_ZeroSizeOrderedHashSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_vtable {
    pub destroy: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test),
    pub delete: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test),
    pub SetUp: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test),
    pub TearDown: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test),
    pub TestBody: unsafe fn(*mut OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test),
    pub Setup: unsafe fn(
        *mut OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_VTABLE: rt::Const<(
    rt::VTable<OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_vtable {
        destroy: OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test::dtor,
        delete: |p0| unsafe {
            OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let key1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"key1".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ));
        let value1 = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"value1".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        let empty = Handle::<OrderedNameDictionary>::internal_new_T_Isolate_ptr_8d6f3(
            <internal_Tagged_c3d49<OrderedNameDictionary>>::internal_new_T_768_ad19d::<OrderedNameDictionary>(
                ro_roots.empty_ordered_property_dictionary(),
            ),
            isolate,
        );
        let mut dict = empty;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfBuckets()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        rt::check!(
            !HasKey_Handle(
                isolate,
                dict,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"!HasKey(isolate, dict, *key1)"
        );
        TestEmptyOrderedHashTable_OrderedNameDictionary(isolate, factory, dict);
        let mut dict = empty;
        rt::check!(
            OrderedNameDictionary::FindEntry::<Isolate>(
                dict.internal_op_arrow_const_e867b().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        TestEmptyOrderedHashTable_OrderedNameDictionary(isolate, factory, dict);
        let mut dict = empty;
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle::<Name>::new_T_669::<String_>(key1),
            DirectHandle::<Object>::new_T_669::<String_>(value1),
            details,
        )
        .ToHandleChecked();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                dict.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        rt::check!(
            HasKey_Handle(
                isolate,
                dict,
                Tagged_Object::new_TaggedImpl_1_usize(key1.internal_op_deref_const_6bcd5().base.base)
            ),
            V8_Fatal,
            c"HasKey(isolate, dict, *key1)"
        );
        let mut dict = empty;
        dict = OrderedNameDictionary::Rehash_Handle(isolate, dict, 0).ToHandleChecked();
        TestEmptyOrderedHashTable_OrderedNameDictionary(isolate, factory, dict);
        let mut dict = empty;
        dict = OrderedHashTable::<OrderedNameDictionary, 3>::Shrink_Handle_Handle_OrderedNameDictionary(isolate, dict);
        TestEmptyOrderedHashTable_OrderedNameDictionary(isolate, factory, dict);
    }
}

pub static OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_test_info_() {
    *OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cccc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroSizeOrderedNameDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2368,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2368,
            ),
            SuiteApiResolver_TestWithNativeContext::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2368,
            ),
            unique_ptr_cccc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test>>(
                    TestFactoryImpl::<OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test>::internal_new_f1fc9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }
}
