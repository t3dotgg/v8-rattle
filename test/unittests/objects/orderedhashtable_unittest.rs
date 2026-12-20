// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/orderedhashtable-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::common::globals::{allocation_type, kSmallOrderedHashMapMinCapacity, kSmallOrderedHashSetMinCapacity};
use crate::src::copies::base::logging::{CmpEQImpl_0611, CmpEQImpl_5af9};
use crate::src::copies::lib::__vector::vector::vector_Handle_Object;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_HeapObject, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_Smi, DirectHandle_String_, DirectHandle_Symbol, HandleScope, Handle_HeapObject, Handle_Object,
    Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_OrderedNameDictionary, Handle_Smi, Handle_String_,
    direct_handle_Object,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::heap_object::{IsOrderedNameDictionary, IsSmallOrderedNameDictionary};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{
    OrderedHashMap, OrderedHashMapHandler, OrderedHashSet, OrderedHashSetHandler, OrderedHashTableHandler_0c82,
    OrderedHashTableHandler_ec30, OrderedHashTableHandler_ed51, OrderedHashTable_OrderedHashMap_2,
    OrderedHashTable_OrderedHashSet_1, OrderedHashTable_OrderedNameDictionary_3, OrderedNameDictionary,
    OrderedNameDictionaryHandler, SmallOrderedHashMap, SmallOrderedHashSet, SmallOrderedHashTable,
    SmallOrderedHashTableImpl_SmallOrderedHashMap, SmallOrderedHashTableImpl_SmallOrderedHashSet,
    SmallOrderedHashTableImpl_SmallOrderedNameDictionary, SmallOrderedNameDictionary,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, READ_ONLY, property_cell_type, property_kind};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_Name, Tagged_Object, Tagged_OrderedHashMap, Tagged_OrderedHashSet, Tagged_OrderedNameDictionary,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_5252_712_c5252, __Cr_make_unique_5338_712_c5338, __Cr_make_unique_5cd1_712_b5cd1,
    __Cr_make_unique_66aa_712_b66aa, __Cr_make_unique_eebb_712_8eebb, __Cr_make_unique_f6bd_712_1f6bd,
    __Cr_unique_ptr_349e_4349e, __Cr_unique_ptr_4357_a4357, __Cr_unique_ptr_51f7_b51f7, __Cr_unique_ptr_665f_c665f,
    __Cr_unique_ptr_6db7_d6db7, __Cr_unique_ptr_a98c_3a98c, __Cr_unique_ptr_b69d_6b69d, __Cr_unique_ptr_ca58_dca58,
    __Cr_unique_ptr_e90d_8e90d, make_unique_0a6d, make_unique_1701, make_unique_1b99, make_unique_27e0,
    make_unique_2b14, make_unique_31c8, make_unique_354a, make_unique_4bc3, make_unique_5a17, make_unique_642d,
    make_unique_692d, make_unique_77d8, make_unique_7d2e, make_unique_80d5, make_unique_8328, make_unique_8910,
    make_unique_89ec, make_unique_8b5d, make_unique_8fd8, make_unique_9579, make_unique_9a3e, make_unique_9b76,
    make_unique_9dab, make_unique_b428, make_unique_b82b, make_unique_cdd3, make_unique_d227, make_unique_de91,
    make_unique_e5c3, make_unique_e8ea, make_unique_ea34, make_unique_f123, make_unique_f2b6, make_unique_fcfc,
    unique_ptr_0d66, unique_ptr_0f3a, unique_ptr_104b, unique_ptr_12c4, unique_ptr_18ff, unique_ptr_1f18,
    unique_ptr_1ff2, unique_ptr_2a64, unique_ptr_2d8d, unique_ptr_35cf, unique_ptr_3f97, unique_ptr_50b0,
    unique_ptr_5715, unique_ptr_57d8, unique_ptr_5e5c, unique_ptr_65f0, unique_ptr_6d1c, unique_ptr_76db,
    unique_ptr_7df4, unique_ptr_8859, unique_ptr_9459, unique_ptr_9e7c, unique_ptr_9f93, unique_ptr_a0ad,
    unique_ptr_aed7, unique_ptr_be37, unique_ptr_cccc, unique_ptr_ccdd, unique_ptr_d799, unique_ptr_d92f,
    unique_ptr_f127,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_4982, CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithNativeContext, SuiteApiResolver_TestWithNativeContext,
};
use crate::test_::unittests::test_utils::{TestWithNativeContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn CopyHashCode(from: DirectHandle_JSReceiver, to: DirectHandle_JSReceiver) {
    let hash = Smi::ToInt(Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(from.op_deref().base.base)));
    JSReceiver::SetIdentityHash(to.op_arrow().op_arrow().op_arrow(), hash);
}

pub unsafe fn Verify(isolate: *mut Isolate, obj: DirectHandle_HeapObject) {}

pub unsafe fn Add_OrderedHashMap(
    isolate: *mut Isolate,
    table: Handle_OrderedHashMap,
    key: Handle_String_,
    value: Handle_String_,
    details: PropertyDetails,
) -> Handle_OrderedHashMap {
    OrderedHashMap::Add(isolate, table, DirectHandle_Object::new_String_(key), DirectHandle_Object::new_String_(value))
        .ToHandleChecked()
}

pub unsafe fn Add_OrderedHashSet(
    isolate: *mut Isolate,
    table: Handle_OrderedHashSet,
    key: Handle_String_,
    value: Handle_String_,
    details: PropertyDetails,
) -> Handle_OrderedHashSet {
    OrderedHashSet::Add_Handle(isolate, table, DirectHandle_Object::new_String_(key)).ToHandleChecked()
}

pub unsafe fn Add_OrderedNameDictionary(
    isolate: *mut Isolate,
    table: Handle_OrderedNameDictionary,
    key: Handle_String_,
    value: Handle_String_,
    details: PropertyDetails,
) -> Handle_OrderedNameDictionary {
    OrderedNameDictionary::Add(
        isolate,
        table,
        DirectHandle_Name::new_String_(key),
        DirectHandle_Object::new_String_(value),
        details,
    )
    .ToHandleChecked()
}

// version for
// OrderedHashMap, OrderedHashSet
pub unsafe fn HasKey_OrderedHashMap_Handle(
    isolate: *mut Isolate,
    table: Handle_OrderedHashMap,
    key: Tagged_Object,
) -> bool {
    OrderedHashTable_OrderedHashMap_2::HasKey(isolate, table.op_deref(), key)
}

pub unsafe fn HasKey_OrderedHashSet_Handle(
    isolate: *mut Isolate,
    table: Handle_OrderedHashSet,
    key: Tagged_Object,
) -> bool {
    OrderedHashTable_OrderedHashSet_1::HasKey(isolate, table.op_deref(), key)
}

pub unsafe fn HasKey_Handle(isolate: *mut Isolate, table: Handle_OrderedNameDictionary, key: Tagged_Object) -> bool {
    OrderedNameDictionary::FindEntry_Isolate(table.op_arrow().op_arrow(), isolate, key).is_found()
}

// version for
// OrderedHashTable, OrderedHashSet
pub unsafe fn Delete_OrderedHashMap(
    isolate: *mut Isolate,
    table: Handle_OrderedHashMap,
    key: Tagged_Object,
) -> Handle_OrderedHashMap {
    OrderedHashTable_OrderedHashMap_2::Delete(isolate, table.op_deref(), key);
    table
}

pub unsafe fn Delete_OrderedHashSet(
    isolate: *mut Isolate,
    table: Handle_OrderedHashSet,
    key: Tagged_Object,
) -> Handle_OrderedHashSet {
    OrderedHashTable_OrderedHashSet_1::Delete(isolate, table.op_deref(), key);
    table
}

pub unsafe fn Delete_OrderedNameDictionary(
    isolate: *mut Isolate,
    table: Handle_OrderedNameDictionary,
    key: Tagged_Object,
) -> Handle_OrderedNameDictionary {
    // OrderedNameDictionary doesn't have Delete, but only DeleteEntry, which
    // requires the key to be deleted to be present
    let entry = OrderedNameDictionary::FindEntry_Isolate(table.op_arrow().op_arrow(), isolate, key);
    if entry.is_not_found() {
        return table;
    }
    OrderedNameDictionary::DeleteEntry(isolate, table, entry)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetInsertion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        // Add existing key.
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_String__DirectHandle_String_(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_String__DirectHandle_String_(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        let key4 = DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
            factory as *mut FactoryBase_Factory,
            42.0,
        ));
        rt::check!(
            !SmallOrderedHashSet::HasKey(set.op_arrow().op_arrow(), isolate, key4),
            V8_Fatal,
            c"!set->HasKey(isolate, key4)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, key4).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(set.op_arrow().op_arrow(), isolate, key4),
            V8_Fatal,
            c"set->HasKey(isolate, key4)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, key4).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(set.op_arrow().op_arrow(), isolate, key4),
            V8_Fatal,
            c"set->HasKey(isolate, key4)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashSetInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_104b);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_104b::release({
                *t_4.p() = make_unique_1b99();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapInsertion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        // Add existing key.
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        let value = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_String__DirectHandle_String_(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_String__DirectHandle_String_(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        let key4 = DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
            factory as *mut FactoryBase_Factory,
            42.0,
        ));
        rt::check!(
            !SmallOrderedHashMap::HasKey(map.op_arrow().op_arrow(), isolate, key4),
            V8_Fatal,
            c"!map->HasKey(isolate, key4)"
        );
        map =
            SmallOrderedHashMap::Add(isolate, map, key4, DirectHandle_Object::new_String__DirectHandle_String_(value))
                .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(map.op_arrow().op_arrow(), isolate, key4),
            V8_Fatal,
            c"map->HasKey(isolate, key4)"
        );
        map =
            SmallOrderedHashMap::Add(isolate, map, key4, DirectHandle_Object::new_String__DirectHandle_String_(value))
                .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(map.op_arrow().op_arrow(), isolate, key4),
            V8_Fatal,
            c"map->HasKey(isolate, key4)"
        );
    }
}

pub static OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashMapInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_be37);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_be37::release({
                *t_4.p() = __Cr_make_unique_5338_712_c5338();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        let key1 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key2),
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key2)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3f97);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                261,
            ),
            unique_ptr_3f97::release({
                *t_4.p() = make_unique_354a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let value = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        let key1 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key2),
        );
        rt::check!(
            !Object::SameValue(
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!Object::SameValue(*key1, *key2)"
        );
        let hash1 = Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base));
        let hash2 = Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base));
        let _cmp = CmpEQImpl_5af9(hash1, hash2);
        rt::check!(_cmp, V8_Fatal, c"hash1 == hash2");
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key2),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key2)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aed7);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                285,
            ),
            unique_ptr_aed7::release({
                *t_4.p() = make_unique_de91();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetGrow_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetGrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        let mut keys = vector_Handle_Object::new();
        let _keys = rt::guard(&raw mut keys);
        for i in 0..254i32 {
            let key = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            vector_Handle_Object::push_back(&raw mut keys, &mut Handle_Object::new_Smi(key));
        }
        for i in 0..4usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        for i in 0..4usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        for i in 4..8usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        for i in 0..8usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        let _cmp = CmpEQImpl_i32_i32(
            8,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        for i in 8..16usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        for i in 0..16usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        let _cmp = CmpEQImpl_i32_i32(
            16,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"16 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            8,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        for i in 16..32usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        for i in 0..32usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        let _cmp = CmpEQImpl_i32_i32(
            32,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            16,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"16 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        for i in 32..64usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        for i in 0..64usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        let _cmp = CmpEQImpl_i32_i32(
            64,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            32,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        for i in 64..128usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        for i in 0..128usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        let _cmp = CmpEQImpl_i32_i32(
            128,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"128 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            64,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        for i in 128..254usize {
            set = SmallOrderedHashSet::Add(
                isolate,
                set,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        for i in 0..254usize {
            rt::check!(
                SmallOrderedHashSet::HasKey(
                    set.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"set->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        }
        let _cmp = CmpEQImpl_i32_i32(
            254,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"254 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            127,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"127 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
    }
}

pub static OrderedHashTableTest_SmallOrderedHashSetGrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashSetGrow_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashSetGrow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f18);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    315,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                315,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                315,
            ),
            unique_ptr_1f18::release({
                *t_4.p() = __Cr_make_unique_eebb_712_8eebb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetGrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapGrow_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapGrow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let mut keys = vector_Handle_Object::new();
        let _keys = rt::guard(&raw mut keys);
        for i in 0..254i32 {
            let key = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            vector_Handle_Object::push_back(&raw mut keys, &mut Handle_Object::new_Smi(key));
        }
        for i in 0..4usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        for i in 0..4usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        for i in 4..8usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        for i in 0..8usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        let _cmp = CmpEQImpl_i32_i32(
            8,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        for i in 8..16usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        for i in 0..16usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        let _cmp = CmpEQImpl_i32_i32(
            16,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"16 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            8,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        for i in 16..32usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        for i in 0..32usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        let _cmp = CmpEQImpl_i32_i32(
            32,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            16,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"16 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        for i in 32..64usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        for i in 0..64usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        let _cmp = CmpEQImpl_i32_i32(
            64,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            32,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"32 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        for i in 64..128usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        for i in 0..128usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        let _cmp = CmpEQImpl_i32_i32(
            128,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"128 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            64,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"64 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        for i in 128..254usize {
            map = SmallOrderedHashMap::Add(
                isolate,
                map,
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
                DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i)),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        for i in 0..254usize {
            rt::check!(
                SmallOrderedHashMap::HasKey(
                    map.op_arrow().op_arrow(),
                    isolate,
                    DirectHandle_Object::new_Object(*vector_Handle_Object::op_index(&raw mut keys, i))
                ),
                V8_Fatal,
                c"map->HasKey(isolate, keys[i])"
            );
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        }
        let _cmp = CmpEQImpl_i32_i32(
            254,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"254 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            127,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"127 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
    }
}

pub static OrderedHashTableTest_SmallOrderedHashMapGrow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedHashMapGrow_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedHashMapGrow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d799);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapGrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    433,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                433,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                433,
            ),
            unique_ptr_d799::release({
                *t_4.p() = make_unique_77d8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapGrow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashTableInsertion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashTableInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::NewOrderedHashMap(factory);
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        // Add a new key.
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        // Add existing key.
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        let value = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"bar".as_ptr(),
            allocation_type::kYoung,
        ));
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_String__DirectHandle_String_(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_String__DirectHandle_String_(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        let key3 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        let key4 = DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
            factory as *mut FactoryBase_Factory,
            42.0,
        ));
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(isolate, map.op_deref(), key4.op_deref()),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
        map = OrderedHashMap::Add(isolate, map, key4, DirectHandle_Object::new_String__DirectHandle_String_(value))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(isolate, map.op_deref(), key4.op_deref()),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
        map = OrderedHashMap::Add(isolate, map, key4, DirectHandle_Object::new_String__DirectHandle_String_(value))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(isolate, map.op_deref(), key4.op_deref()),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key4)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashTableInsertion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashTableInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashTableInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_76db);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashTableInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    558,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                558,
            ),
            unique_ptr_76db::release({
                *t_4.p() = __Cr_make_unique_5cd1_712_b5cd1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashTableInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::NewOrderedHashMap(factory);
        let key1 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        let value = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key2),
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key2),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12c4);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapDuplicateHashCode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    641,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                641,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                641,
            ),
            unique_ptr_12c4::release({
                *t_4.p() = make_unique_9a3e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapDuplicateHashCode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"bar".as_ptr(),
            allocation_type::kYoung,
        ));
        let mut map = Factory::NewOrderedHashMap(factory);
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_String__DirectHandle_String_(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        let key3 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::Delete(isolate, *map, *key3)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::Delete(isolate, *map, *key3)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        // Delete non existent key from non empty hash table
        map = OrderedHashTable_OrderedHashMap_2::Shrink_Handle(isolate, map);
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key2)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key3)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashMapDeletion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashMapDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashMapDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f93);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    666,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                666,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                666,
            ),
            unique_ptr_9f93::release({
                *t_4.p() = make_unique_692d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let value1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"bar".as_ptr(),
            allocation_type::kYoung,
        ));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !SmallOrderedHashMap::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_String__DirectHandle_String_(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"SmallOrderedHashMap::Delete(isolate, *map, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashMap::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"SmallOrderedHashMap::Delete(isolate, *map, *key3)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        rt::check!(
            !SmallOrderedHashMap::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key3)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == map->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        // Delete non existent key from non empty hash table
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key3)"
        );
        rt::check!(
            !SmallOrderedHashMap::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!map->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6db7_d6db7);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    788,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                788,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                788,
            ),
            __Cr_unique_ptr_6db7_d6db7::release({
                *t_4.p() = make_unique_cdd3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map = Factory::NewOrderedHashMap(factory);
        let key1 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        let value = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        map = OrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let key2 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key2),
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a98c_3a98c);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    909,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                909,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                909,
            ),
            __Cr_unique_ptr_a98c_3a98c::release({
                *t_4.p() = make_unique_b428();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map =
            Factory::NewSmallOrderedHashMap(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let key1 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        let value = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        map = SmallOrderedHashMap::Add(
            isolate,
            map,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(value),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key2),
        );
        rt::check!(
            !SmallOrderedHashMap::Delete(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashMap::Delete(isolate, *map, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashMap(map));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
                map.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1)
            ),
            V8_Fatal,
            c"map->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashMap::HasKey(
                map.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key2)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_65f0);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashMapDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    937,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                937,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                937,
            ),
            unique_ptr_65f0::release({
                *t_4.p() = make_unique_31c8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashMapDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashSetDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = Factory::NewOrderedHashSet(factory);
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let key2 = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle_Object::new_String__DirectHandle_String_(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        let key3 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::Delete(isolate, *set, *key3)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::Delete(isolate, *set, *key3)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfDeletedElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        // Delete non existent key from non empty hash table
        set = OrderedHashTable_OrderedHashSet_1::Shrink_Handle(isolate, set);
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key2)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key3)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashSetDeletion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashSetDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashSetDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d1c);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashSetDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    965,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                965,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                965,
            ),
            unique_ptr_6d1c::release({
                *t_4.p() = make_unique_8328();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashSetDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        // Delete from an empty hash table
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !SmallOrderedHashSet::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            factory as *mut FactoryBase_Factory,
            c"foo".as_ptr(),
            allocation_type::kYoung,
        ));
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_String__DirectHandle_String_(key2))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        let key3 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"SmallOrderedHashSet::Delete(isolate, *set, *key1)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            3,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key3)"
        );
        rt::check!(
            SmallOrderedHashSet::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"SmallOrderedHashSet::Delete(isolate, *set, *key3)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        rt::check!(
            !SmallOrderedHashSet::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key3)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            4,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == set->NumberOfDeletedElements()");
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        // Delete non existent key from non empty hash table
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key3)"
        );
        rt::check!(
            !SmallOrderedHashSet::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_String__DirectHandle_String_(key2)
            ),
            V8_Fatal,
            c"!set->HasKey(isolate, key2)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Symbol_DirectHandle_Symbol(key3)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0d66);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1085,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1085,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1085,
            ),
            unique_ptr_0d66::release({
                *t_4.p() = make_unique_8fd8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set = Factory::NewOrderedHashSet(factory);
        let key1 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let key2 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key2),
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9459);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashSetDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1204,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1204,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1204,
            ),
            unique_ptr_9459::release({
                *t_4.p() = make_unique_9b76();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashSetDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set =
            Factory::NewSmallOrderedHashSet(factory, kSmallOrderedHashSetMinCapacity, allocation_type::kYoung);
        let key1 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        set = SmallOrderedHashSet::Add(isolate, set, DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1))
            .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        let key2 = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectWithNullProto(factory));
        CopyHashCode(
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key1),
            DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(key2),
        );
        rt::check!(
            !SmallOrderedHashSet::Delete(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            ),
            V8_Fatal,
            c"!SmallOrderedHashSet::Delete(isolate, *set, *key2)"
        );
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedHashSet(set));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
                set.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfDeletedElements()");
        rt::check!(
            SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key1)
            ),
            V8_Fatal,
            c"set->HasKey(isolate, key1)"
        );
        rt::check!(
            !SmallOrderedHashSet::HasKey(
                set.op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(key2)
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e5c);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedHashSetDuplicateHashCodeDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1231,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1231,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1231,
            ),
            unique_ptr_5e5c::release({
                *t_4.p() = make_unique_b82b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedHashSetDuplicateHashCodeDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set: Handle_HeapObject = OrderedHashTableHandler_0c82::Allocate(isolate, 4).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
        // Add a new key.
        let key1 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        set = OrderedHashSetHandler::Add(isolate, set, DirectHandle_Object::new_Smi(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
        rt::check!(
            OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        // Add existing key.
        set = OrderedHashSetHandler::Add(isolate, set, DirectHandle_Object::new_Smi(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
        rt::check!(
            OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::Is(DirectHandle_HeapObject::new_HeapObject(set)),
            V8_Fatal,
            c"SmallOrderedHashSet::Is(set)"
        );
        for i in 0..1024i32 {
            let key_i = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            set = OrderedHashSetHandler::Add(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key_i))
                .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
            let mut j: i32 = 0;
            while j <= i {
                let key_j = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(j), isolate);
                rt::check!(
                    OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key_j)),
                    V8_Fatal,
                    c"OrderedHashSetHandler::HasKey(isolate, set, key_j)"
                );
                j = j.wrapping_add(1);
            }
        }
        rt::check!(
            OrderedHashSet::Is(DirectHandle_HeapObject::new_HeapObject(set)),
            V8_Fatal,
            c"OrderedHashSet::Is(set)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f127);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashSetHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1258,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1258,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1258,
            ),
            unique_ptr_f127::release({
                *t_4.p() = make_unique_f123();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashSetHandlerInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map: Handle_HeapObject = OrderedHashTableHandler_ed51::Allocate(isolate, 4).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
        // Add a new key.
        let key1 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        map = OrderedHashMapHandler::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
        rt::check!(
            OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        // Add existing key.
        map = OrderedHashMapHandler::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
        rt::check!(
            OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::Is(DirectHandle_HeapObject::new_HeapObject(map)),
            V8_Fatal,
            c"SmallOrderedHashMap::Is(map)"
        );
        for i in 0..1024i32 {
            let key_i = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            let value_i = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(i), isolate);
            map = OrderedHashMapHandler::Add(
                isolate,
                map,
                DirectHandle_Object::new_Smi_DirectHandle_Smi(key_i),
                DirectHandle_Object::new_Smi_DirectHandle_Smi(value_i),
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
            let mut j: i32 = 0;
            while j <= i {
                let key_j = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(j), isolate);
                rt::check!(
                    OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key_j)),
                    V8_Fatal,
                    c"OrderedHashMapHandler::HasKey(isolate, map, key_j)"
                );
                j = j.wrapping_add(1);
            }
        }
        rt::check!(
            OrderedHashMap::Is(DirectHandle_HeapObject::new_HeapObject(map)),
            V8_Fatal,
            c"OrderedHashMap::Is(map)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_b69d_6b69d);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1291,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1291,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1291,
            ),
            __Cr_unique_ptr_b69d_6b69d::release({
                *t_4.p() = make_unique_1701();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapHandlerInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut set: Handle_HeapObject = OrderedHashTableHandler_0c82::Allocate(isolate, 4).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
        // Add a new key.
        let key1 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        set = OrderedHashSetHandler::Add(isolate, set, DirectHandle_Object::new_Smi(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
        rt::check!(
            OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        // Add existing key.
        set = OrderedHashSetHandler::Add(isolate, set, DirectHandle_Object::new_Smi(key1)).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
        rt::check!(
            OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::Is(DirectHandle_HeapObject::new_HeapObject(set)),
            V8_Fatal,
            c"SmallOrderedHashSet::Is(set)"
        );
        // Remove a non-existing key.
        let key2 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
        OrderedHashTableHandler_0c82::Delete(isolate, set, DirectHandle_Object::new_Smi(key2));
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
        rt::check!(
            OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        rt::check!(
            !OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key2)),
            V8_Fatal,
            c"!OrderedHashSetHandler::HasKey(isolate, set, key2)"
        );
        rt::check!(
            SmallOrderedHashSet::Is(DirectHandle_HeapObject::new_HeapObject(set)),
            V8_Fatal,
            c"SmallOrderedHashSet::Is(set)"
        );
        // Remove an existing key.
        OrderedHashTableHandler_0c82::Delete(isolate, set, DirectHandle_Object::new_Smi(key1));
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(set));
        rt::check!(
            !OrderedHashTableHandler_0c82::HasKey(isolate, set, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"!OrderedHashSetHandler::HasKey(isolate, set, key1)"
        );
        rt::check!(
            SmallOrderedHashSet::Is(DirectHandle_HeapObject::new_HeapObject(set)),
            V8_Fatal,
            c"SmallOrderedHashSet::Is(set)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4357_a4357);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashSetHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1329,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1329,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1329,
            ),
            __Cr_unique_ptr_4357_a4357::release({
                *t_4.p() = make_unique_0a6d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashSetHandlerDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut map: Handle_HeapObject = OrderedHashTableHandler_ed51::Allocate(isolate, 4).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
        // Add a new key.
        let key1 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        rt::check!(
            !OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        map = OrderedHashMapHandler::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
        rt::check!(
            OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        // Add existing key.
        map = OrderedHashMapHandler::Add(
            isolate,
            map,
            DirectHandle_Object::new_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
        rt::check!(
            OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::Is(DirectHandle_HeapObject::new_HeapObject(map)),
            V8_Fatal,
            c"SmallOrderedHashMap::Is(map)"
        );
        // Remove a non-existing key.
        let key2 = Handle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(2), isolate);
        OrderedHashTableHandler_ed51::Delete(isolate, map, DirectHandle_Object::new_Smi(key2));
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
        rt::check!(
            OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        rt::check!(
            !OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key2)),
            V8_Fatal,
            c"!OrderedHashMapHandler::HasKey(isolate, map, key2)"
        );
        rt::check!(
            SmallOrderedHashMap::Is(DirectHandle_HeapObject::new_HeapObject(map)),
            V8_Fatal,
            c"SmallOrderedHashMap::Is(map)"
        );
        // Remove an existing key.
        OrderedHashTableHandler_ed51::Delete(isolate, map, DirectHandle_Object::new_Smi(key1));
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(map));
        rt::check!(
            !OrderedHashTableHandler_ed51::HasKey(isolate, map, Handle_Object::new_Smi(key1)),
            V8_Fatal,
            c"!OrderedHashMapHandler::HasKey(isolate, map, key1)"
        );
        rt::check!(
            SmallOrderedHashMap::Is(DirectHandle_HeapObject::new_HeapObject(map)),
            V8_Fatal,
            c"SmallOrderedHashMap::Is(map)"
        );
    }
}

pub static OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_35cf);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedHashMapHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1365,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1365,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1365,
            ),
            unique_ptr_35cf::release({
                *t_4.p() = make_unique_27e0();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedHashMapHandlerDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryInsertion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict: Handle_OrderedNameDictionary =
            OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let key2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f3a);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1404,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1404,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1404,
            ),
            unique_ptr_0f3a::release({
                *t_4.p() = make_unique_8b5d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict: Handle_OrderedNameDictionary =
            OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let mut entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        let _cmp = CmpEQImpl_0611(entry, InternalIndex::new(0));
        rt::check!(_cmp, V8_Fatal, c"entry == InternalIndex(0)");
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let key2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let _cmp = CmpEQImpl_0611(entry, InternalIndex::new(0));
        rt::check!(_cmp, V8_Fatal, c"entry == InternalIndex(0)");
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e90d_8e90d);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryFindEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1438,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1438,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1438,
            ),
            __Cr_unique_ptr_e90d_8e90d::release({
                *t_4.p() = make_unique_e5c3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryFindEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict: Handle_OrderedNameDictionary =
            OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        let mut found = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            OrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry),
            isolate,
        );
        let _cmp = CmpEQImpl_4982(found.op_deref(), value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"baz".as_ptr(), __size_: 3 },
        ));
        OrderedNameDictionary::ValueAtPut(
            dict.op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(other_value.op_deref().base.base),
        );
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        found = direct_handle_Object(OrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), other_value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        let key2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        found = direct_handle_Object(OrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), other_value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
        );
        found = direct_handle_Object(OrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        OrderedNameDictionary::ValueAtPut(
            dict.op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(other_value.op_deref().base.base),
        );
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        found = direct_handle_Object(OrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), other_value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d92f);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryValueAtAndValueAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1478,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1478,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1478,
            ),
            unique_ptr_d92f::release({
                *t_4.p() = make_unique_89ec();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryValueAtAndValueAtPut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict: Handle_OrderedNameDictionary =
            OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        let mut found = OrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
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
        OrderedNameDictionary::DetailsAtPut(dict.op_arrow().op_arrow(), entry, other);
        found = OrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
        let key2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        found = OrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
        );
        OrderedNameDictionary::DetailsAtPut(dict.op_arrow().op_arrow(), entry, other);
        found = OrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ca58_dca58);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryDetailsAtAndDetailsAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1539,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1539,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1539,
            ),
            __Cr_unique_ptr_ca58_dca58::release({
                *t_4.p() = make_unique_fcfc();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let key2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a64);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1596,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1596,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1596,
            ),
            unique_ptr_2a64::release({
                *t_4.p() = __Cr_make_unique_f6bd_712_1f6bd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        rt::large!(buf, [i8; 10]);
        for i in 0..SmallOrderedHashTable::kMaxCapacity {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            let key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_String__DirectHandle_String_(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        }
        let _cmp = CmpEQImpl_i32_i32(
            SmallOrderedHashTable::kMaxCapacity / SmallOrderedHashTable::kLoadFactor,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"SmallOrderedNameDictionary::kMaxCapacity / SmallOrderedNameDictionary::kLoadFactor == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            SmallOrderedHashTable::kMaxCapacity,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"SmallOrderedNameDictionary::kMaxCapacity == dict->NumberOfElements()");
        rt::check!(
            SmallOrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle_Name::new_String__DirectHandle_String_(value),
                DirectHandle_Object::new_String__DirectHandle_String_(value),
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7df4);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryInsertionMax".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1629,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1629,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1629,
            ),
            unique_ptr_7df4::release({
                *t_4.p() = make_unique_7d2e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryInsertionMax_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        rt::check!(entry.is_found(), V8_Fatal, c"entry.is_found()");
        let key2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d8d);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryFindEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1657,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1657,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1657,
            ),
            unique_ptr_2d8d::release({
                *t_4.p() = make_unique_8910();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryFindEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        let mut found = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            SmallOrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry),
            isolate,
        );
        let _cmp = CmpEQImpl_4982(found.op_deref(), value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"baz".as_ptr(), __size_: 3 },
        ));
        SmallOrderedNameDictionary::ValueAtPut(
            dict.op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(other_value.op_deref().base.base),
        );
        entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        found = direct_handle_Object(SmallOrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), other_value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        let key2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        found = direct_handle_Object(SmallOrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), other_value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
        );
        found = direct_handle_Object(SmallOrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        SmallOrderedNameDictionary::ValueAtPut(
            dict.op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(other_value.op_deref().base.base),
        );
        entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        found = direct_handle_Object(SmallOrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), other_value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_665f_c665f);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryValueAtAndValueAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1695,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1695,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1695,
            ),
            __Cr_unique_ptr_665f_c665f::release({
                *t_4.p() = make_unique_ea34();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryValueAtAndValueAtPut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key1).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let mut entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        let mut found = SmallOrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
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
        SmallOrderedNameDictionary::DetailsAtPut(dict.op_arrow().op_arrow(), entry, other);
        found = SmallOrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
        let key2 = DirectHandle_Symbol::new_Symbol(Factory::NewSymbol(factory, allocation_type::kOld));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key2).is_not_found()"
        );
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_Symbol_DirectHandle_Symbol(key2),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(0),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == dict->FindEntry(isolate, *key1)");
        let _cmp = CmpEQImpl_0611(
            InternalIndex::new(1),
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(1) == dict->FindEntry(isolate, *key2)");
        entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base),
        );
        found = SmallOrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
        let _cmp = CmpNEImpl_Tagged_Smi_ref_Tagged_Smi_ref(
            PropertyDetails::Empty(property_cell_type::kNoCell).AsSmi(),
            found.AsSmi(),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyDetails::Empty().AsSmi() != found.AsSmi()");
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(other.AsSmi(), found.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"other.AsSmi() == found.AsSmi()");
        entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base),
        );
        SmallOrderedNameDictionary::DetailsAtPut(dict.op_arrow().op_arrow(), entry, other);
        found = SmallOrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5715);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1757,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1757,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1757,
            ),
            unique_ptr_5715::release({
                *t_4.p() = make_unique_9dab();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryDetailsAtAndDetailsAtPut_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        let _cmp = CmpEQImpl_i32_i32(
            PropertyArray::kNoHashSentinel,
            SmallOrderedNameDictionary::Hash(dict.op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"PropertyArray::kNoHashSentinel == dict->Hash()");
        SmallOrderedNameDictionary::SetHash(dict.op_arrow().op_arrow(), 100);
        let _cmp = CmpEQImpl_i32_i32(100, SmallOrderedNameDictionary::Hash(dict.op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"100 == dict->Hash()");
        rt::large!(buf, [i8; 10]);
        for i in 0..SmallOrderedHashTable::kMaxCapacity {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            let key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_String__DirectHandle_String_(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
            let _cmp = CmpEQImpl_i32_i32(100, SmallOrderedNameDictionary::Hash(dict.op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"100 == dict->Hash()");
        }
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8859);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionarySetAndMigrateHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1814,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1814,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1814,
            ),
            unique_ptr_8859::release({
                *t_4.p() = __Cr_make_unique_66aa_712_b66aa();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionarySetAndMigrateHash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict: Handle_OrderedNameDictionary =
            OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        let _cmp =
            CmpEQImpl_i32_i32(PropertyArray::kNoHashSentinel, OrderedNameDictionary::Hash(dict.op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"PropertyArray::kNoHashSentinel == dict->Hash()");
        OrderedNameDictionary::SetHash(dict.op_arrow().op_arrow(), 100);
        let _cmp = CmpEQImpl_i32_i32(100, OrderedNameDictionary::Hash(dict.op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"100 == dict->Hash()");
        rt::large!(buf, [i8; 10]);
        let mut i: i32 = 0;
        while i <= 1024 {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            let key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = OrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_String__DirectHandle_String_(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
            let _cmp = CmpEQImpl_i32_i32(100, OrderedNameDictionary::Hash(dict.op_arrow().op_arrow()));
            rt::check!(_cmp, V8_Fatal, c"100 == dict->Hash()");
            i = i.wrapping_add(1);
        }
    }
}

pub static OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0ad);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionarySetAndMigrateHash".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1838,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1838,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1838,
            ),
            unique_ptr_a0ad::release({
                *t_4.p() = __Cr_make_unique_5252_712_c5252();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionarySetAndMigrateHash_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut table: Handle_HeapObject = OrderedHashTableHandler_ec30::Allocate(isolate, 4).ToHandleChecked();
        rt::check!(IsSmallOrderedNameDictionary(table.op_deref()), V8_Fatal, c"IsSmallOrderedNameDictionary(*table)");
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(table));
        // Add a new key.
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let mut key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        table = OrderedNameDictionaryHandler::Add(
            isolate,
            table,
            DirectHandle_Name::new_String__DirectHandle_String_(key),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(table));
        rt::check!(IsSmallOrderedNameDictionary(table.op_deref()), V8_Fatal, c"IsSmallOrderedNameDictionary(*table)");
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.op_deref(),
                Tagged_Name::new_String_(key.op_deref())
            )
            .is_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        rt::large!(buf, [i8; 10]);
        for i in 0..1024i32 {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                Isolate::factory(isolate),
                string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            table = OrderedNameDictionaryHandler::Add(
                isolate,
                table,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_String__DirectHandle_String_(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_HeapObject(table));
            let mut j: i32 = 0;
            while j <= i {
                let _cmp = CmpLTImpl_i32_i32(
                    0,
                    rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(j)),
                );
                rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", j)");
                let key_j = DirectHandle_Name::new_String_(Factory::InternalizeUtf8String(
                    Isolate::factory(isolate),
                    string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
                ));
                rt::check!(
                    OrderedNameDictionaryHandler::FindEntry(isolate, table.op_deref(), key_j.op_deref()).is_found(),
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
                let key_j = DirectHandle_Name::new_String_(Factory::InternalizeUtf8String(
                    Isolate::factory(isolate),
                    string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
                ));
                rt::check!(
                    OrderedNameDictionaryHandler::FindEntry(isolate, table.op_deref(), key_j.op_deref()).is_not_found(),
                    V8_Fatal,
                    c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key_j) .is_not_found()"
                );
            }
        }
        rt::check!(IsOrderedNameDictionary(table.op_deref()), V8_Fatal, c"IsOrderedNameDictionary(*table)");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57d8);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryHandlerInsertion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1861,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1861,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1861,
            ),
            unique_ptr_57d8::release({
                *t_4.p() = make_unique_4bc3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryHandlerInsertion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut table: Handle_HeapObject = OrderedHashTableHandler_ec30::Allocate(isolate, 4).ToHandleChecked();
        rt::check!(IsSmallOrderedNameDictionary(table.op_deref()), V8_Fatal, c"IsSmallOrderedNameDictionary(*table)");
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(table));
        // Add a new key.
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        let key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let key2 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"foo2".as_ptr(), __size_: 4 },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        table = OrderedNameDictionaryHandler::Add(
            isolate,
            table,
            DirectHandle_Name::new_String__DirectHandle_String_(key),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(table));
        rt::check!(IsSmallOrderedNameDictionary(table.op_deref()), V8_Fatal, c"IsSmallOrderedNameDictionary(*table)");
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.op_deref(),
                Tagged_Name::new_String_(key.op_deref())
            )
            .is_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        // Remove a non-existing key.
        OrderedHashTableHandler_ec30::Delete(
            isolate,
            table,
            DirectHandle_Object::new_String__DirectHandle_String_(key2),
        );
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(table));
        rt::check!(IsSmallOrderedNameDictionary(table.op_deref()), V8_Fatal, c"IsSmallOrderedNameDictionary(*table)");
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.op_deref(),
                Tagged_Name::new_String_(key2.op_deref())
            )
            .is_not_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key2) .is_not_found()"
        );
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.op_deref(),
                Tagged_Name::new_String_(key.op_deref())
            )
            .is_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_found()"
        );
        // Remove an existing key.
        OrderedHashTableHandler_ec30::Delete(
            isolate,
            table,
            DirectHandle_Object::new_String__DirectHandle_String_(key),
        );
        Verify(isolate, DirectHandle_HeapObject::new_HeapObject(table));
        rt::check!(IsSmallOrderedNameDictionary(table.op_deref()), V8_Fatal, c"IsSmallOrderedNameDictionary(*table)");
        rt::check!(
            OrderedNameDictionaryHandler::FindEntry(
                isolate,
                table.op_deref(),
                Tagged_Name::new_String_(key.op_deref())
            )
            .is_not_found(),
            V8_Fatal,
            c"OrderedNameDictionaryHandler::FindEntry(isolate, *table, *key) .is_not_found()"
        );
        rt::check!(IsSmallOrderedNameDictionary(table.op_deref()), V8_Fatal, c"IsSmallOrderedNameDictionary(*table)");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_349e_4349e);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryHandlerDeletion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1911,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1911,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1911,
            ),
            __Cr_unique_ptr_349e_4349e::release({
                *t_4.p() = make_unique_e8ea();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryHandlerDeletion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionarySetEntry_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict: Handle_OrderedNameDictionary =
            OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        let key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let mut entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        let mut found = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            OrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry),
            isolate,
        );
        let _cmp = CmpEQImpl_4982(found.op_deref(), value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"baz".as_ptr(), __size_: 3 },
        ));
        let other_details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            READ_ONLY,
            property_cell_type::kNoCell,
            0,
        );
        OrderedNameDictionary::SetEntry(
            dict.op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            Tagged_Object::new_TaggedImpl_1_usize(other_value.op_deref().base.base),
            other_details,
        );
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        found = direct_handle_Object(OrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), other_value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        found = direct_handle_Object(
            OrderedHashTable_OrderedNameDictionary_3::KeyAt(
                dict.op_arrow().op_arrow() as *mut OrderedHashTable_OrderedNameDictionary_3,
                entry,
            ),
            isolate,
        );
        let _cmp = CmpEQImpl_4982(found.op_deref(), key.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *key");
        let found_details = OrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(found_details.AsSmi(), other_details.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"found_details.AsSmi() == other_details.AsSmi()");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionarySetEntry_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_51f7_b51f7);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionarySetEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1953,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1953,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1953,
            ),
            __Cr_unique_ptr_51f7_b51f7::release({
                *t_4.p() = make_unique_9579();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionarySetEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfDeletedElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        let mut entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        let mut found = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            SmallOrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry),
            isolate,
        );
        let _cmp = CmpEQImpl_4982(found.op_deref(), value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *value");
        // Change the value
        let other_value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"baz".as_ptr(), __size_: 3 },
        ));
        let other_details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kAccessor,
            READ_ONLY,
            property_cell_type::kNoCell,
            0,
        );
        SmallOrderedNameDictionary::SetEntry(
            dict.op_arrow().op_arrow(),
            entry,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            Tagged_Object::new_TaggedImpl_1_usize(other_value.op_deref().base.base),
            other_details,
        );
        entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        found = direct_handle_Object(SmallOrderedNameDictionary::ValueAt(dict.op_arrow().op_arrow(), entry), isolate);
        let _cmp = CmpEQImpl_4982(found.op_deref(), other_value.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *other_value");
        found = direct_handle_Object(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::KeyAt(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                entry,
            ),
            isolate,
        );
        let _cmp = CmpEQImpl_4982(found.op_deref(), key.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*found == *key");
        let found_details = SmallOrderedNameDictionary::DetailsAt(dict.op_arrow().op_arrow(), entry);
        let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(found_details.AsSmi(), other_details.AsSmi());
        rt::check!(_cmp, V8_Fatal, c"found_details.AsSmi() == other_details.AsSmi()");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_50b0);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionarySetEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1997,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1997,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                1997,
            ),
            unique_ptr_50b0::release({
                *t_4.p() = make_unique_d227();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionarySetEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict: Handle_OrderedNameDictionary =
            OrderedNameDictionary::Allocate(isolate, 2, allocation_type::kYoung).ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let mut key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = OrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        let mut entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        dict = OrderedNameDictionary::DeleteEntry(isolate, dict, entry);
        entry = OrderedNameDictionary::FindEntry_Isolate(
            dict.op_arrow().op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        rt::large!(buf, [i8; 10]);
        let _cmp = CmpLTImpl_i32_i32(OrderedNameDictionaryHandler::Capacity(dict.op_deref().base), 100);
        rt::check!(_cmp, V8_Fatal, c"OrderedNameDictionaryHandler::Capacity(*dict) < 100");
        for i in 0..100i32 {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = OrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_String__DirectHandle_String_(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
        }
        let _cmp = CmpEQImpl_i32_i32(
            100,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"100 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        for i in 0..100i32 {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            entry = OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            );
            dict = OrderedNameDictionary::DeleteEntry(isolate, dict, entry);
            Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(dict));
            entry = OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            );
            rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        }
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
    }
}

pub static OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_test_info_() {
    *OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_18ff);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OrderedNameDictionaryDeleteEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2040,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2040,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2040,
            ),
            unique_ptr_18ff::release({
                *t_4.p() = make_unique_5a17();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_OrderedNameDictionaryDeleteEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut dict =
            Factory::NewSmallOrderedNameDictionary(factory, kSmallOrderedHashMapMinCapacity, allocation_type::kYoung);
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let mut key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let value = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"bar".as_ptr(), __size_: 3 },
        ));
        rt::check!(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base)
            )
            .is_not_found(),
            V8_Fatal,
            c"dict->FindEntry(isolate, *key).is_not_found()"
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        dict = SmallOrderedNameDictionary::Add(
            isolate,
            dict,
            DirectHandle_Name::new_String__DirectHandle_String_(key),
            DirectHandle_Object::new_String__DirectHandle_String_(value),
            details,
        )
        .ToHandleChecked();
        Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        let _cmp = CmpEQImpl_i32_i32(
            2,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            1,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfDeletedElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        let mut entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        let _cmp = CmpEQImpl_0611(InternalIndex::new(0), entry);
        rt::check!(_cmp, V8_Fatal, c"InternalIndex(0) == entry");
        dict = SmallOrderedNameDictionary::DeleteEntry(isolate, dict, entry);
        entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
            dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        rt::large!(buf, [i8; 10]);
        let _cmp = CmpLTImpl_i32_i32(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Capacity(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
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
            key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            dict = SmallOrderedNameDictionary::Add(
                isolate,
                dict,
                DirectHandle_Name::new_String__DirectHandle_String_(key),
                DirectHandle_Object::new_String__DirectHandle_String_(value),
                details,
            )
            .ToHandleChecked();
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
        }
        let _cmp = CmpEQImpl_i32_i32(
            SmallOrderedHashTable::kMaxCapacity,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"SmallOrderedNameDictionary::kMaxCapacity == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfDeletedElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
        for i in 0..SmallOrderedHashTable::kMaxCapacity {
            let _cmp = CmpLTImpl_i32_i32(
                0,
                rt::snprintf(buf as *mut i8, size_of::<[i8; 10]>(), c"foo%d".as_ptr(), rt::va!(i)),
            );
            rt::check!(_cmp, V8_Fatal, c"0 < snprintf(buf, sizeof(buf), \"foo%d\", i)");
            key = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
                factory,
                string_view::__Cr_new_i8_ptr_1bb49(buf as *const i8),
            ));
            entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            );
            dict = SmallOrderedNameDictionary::DeleteEntry(isolate, dict, entry);
            Verify(isolate, DirectHandle_HeapObject::new_SmallOrderedNameDictionary(dict));
            entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                dict.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            );
            rt::check!(entry.is_not_found(), V8_Fatal, c"entry.is_not_found()");
        }
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfDeletedElements(
                dict.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfDeletedElements()");
    }
}

pub static OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_test_info_() {
    *OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ff2);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmallOrderedNameDictionaryDeleteEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2101,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2101,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2101,
            ),
            unique_ptr_1ff2::release({
                *t_4.p() = make_unique_2b14();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_SmallOrderedNameDictionaryDeleteEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

pub unsafe fn TestEmptyOrderedHashTable_OrderedHashMap(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle_OrderedHashMap,
) {
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfElements()");
    let details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let key1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"key1".as_ptr(), __size_: 4 },
    );
    let value1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"value1".as_ptr(), __size_: 6 },
    );
    table = Add_OrderedHashMap(isolate, table, key1, value1, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(table));
    let _cmp = CmpEQImpl_i32_i32(
        1,
        OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
    rt::check!(
        HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key2".as_ptr(), __size_: 4 });
    let value2 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value2".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key2)"
    );
    table = Add_OrderedHashMap(isolate, table, key2, value2, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(table));
    let _cmp = CmpEQImpl_i32_i32(
        2,
        OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == table->NumberOfElements()");
    rt::check!(
        HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key3".as_ptr(), __size_: 4 });
    let value3 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value3".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key3)"
    );
    table = Add_OrderedHashMap(isolate, table, key3, value3, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    rt::check!(
        HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    rt::check!(
        HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key4".as_ptr(), __size_: 4 });
    let value4 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value4".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Delete_OrderedHashMap(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base));
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Add_OrderedHashMap(isolate, table, key4, value4, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(table));
    let _cmp = CmpEQImpl_i32_i32(
        4,
        OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    rt::check!(
        HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    table = Delete_OrderedHashMap(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base));
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashMap(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        1,
        OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey_OrderedHashMap_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
}

pub unsafe fn TestEmptyOrderedHashTable_OrderedHashSet(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle_OrderedHashSet,
) {
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfElements()");
    let details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let key1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"key1".as_ptr(), __size_: 4 },
    );
    let value1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"value1".as_ptr(), __size_: 6 },
    );
    table = Add_OrderedHashSet(isolate, table, key1, value1, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(table));
    let _cmp = CmpEQImpl_i32_i32(
        1,
        OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
    rt::check!(
        HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key2".as_ptr(), __size_: 4 });
    let value2 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value2".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key2)"
    );
    table = Add_OrderedHashSet(isolate, table, key2, value2, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(table));
    let _cmp = CmpEQImpl_i32_i32(
        2,
        OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == table->NumberOfElements()");
    rt::check!(
        HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key3".as_ptr(), __size_: 4 });
    let value3 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value3".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key3)"
    );
    table = Add_OrderedHashSet(isolate, table, key3, value3, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    rt::check!(
        HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    rt::check!(
        HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key4".as_ptr(), __size_: 4 });
    let value4 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value4".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Delete_OrderedHashSet(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base));
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Add_OrderedHashSet(isolate, table, key4, value4, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(table));
    let _cmp = CmpEQImpl_i32_i32(
        4,
        OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    rt::check!(
        HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    table = Delete_OrderedHashSet(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base));
    Verify(isolate, DirectHandle_HeapObject::new_OrderedHashSet(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        1,
        OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey_OrderedHashSet_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
}

pub unsafe fn TestEmptyOrderedHashTable_OrderedNameDictionary(
    isolate: *mut Isolate,
    factory: *mut Factory,
    mut table: Handle_OrderedNameDictionary,
) {
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfElements()");
    let details = PropertyDetails::Empty(property_cell_type::kNoCell);
    let key1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"key1".as_ptr(), __size_: 4 },
    );
    let value1 = Factory::InternalizeUtf8String(
        Isolate::factory(isolate),
        string_view { __data_: c"value1".as_ptr(), __size_: 6 },
    );
    table = Add_OrderedNameDictionary(isolate, table, key1, value1, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(table));
    let _cmp = CmpEQImpl_i32_i32(
        1,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfElements()");
    rt::check!(
        HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    let key2 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key2".as_ptr(), __size_: 4 });
    let value2 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value2".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key2)"
    );
    table = Add_OrderedNameDictionary(isolate, table, key2, value2, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(table));
    let _cmp = CmpEQImpl_i32_i32(
        2,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == table->NumberOfElements()");
    rt::check!(
        HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    let key3 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key3".as_ptr(), __size_: 4 });
    let value3 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value3".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key3)"
    );
    table = Add_OrderedNameDictionary(isolate, table, key3, value3, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    rt::check!(
        HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key1)"
    );
    rt::check!(
        HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key2.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key2)"
    );
    rt::check!(
        HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key3.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key3)"
    );
    let key4 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"key4".as_ptr(), __size_: 4 });
    let value4 = Factory::InternalizeUtf8String(factory, string_view { __data_: c"value4".as_ptr(), __size_: 6 });
    rt::check!(
        !HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table =
        Delete_OrderedNameDictionary(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base));
    Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
    table = Add_OrderedNameDictionary(isolate, table, key4, value4, details);
    Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(table));
    let _cmp = CmpEQImpl_i32_i32(
        4,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == table->NumberOfDeletedElements()");
    rt::check!(
        HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    rt::check!(
        HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"HasKey(isolate, table, *key4)"
    );
    table =
        Delete_OrderedNameDictionary(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base));
    Verify(isolate, DirectHandle_HeapObject::new_OrderedNameDictionary(table));
    let _cmp = CmpEQImpl_i32_i32(
        3,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"3 == table->NumberOfElements()");
    let _cmp = CmpEQImpl_i32_i32(
        1,
        OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == table->NumberOfDeletedElements()");
    rt::check!(
        !HasKey_Handle(isolate, table, Tagged_Object::new_TaggedImpl_1_usize(key4.op_deref().base.base)),
        V8_Fatal,
        c"!HasKey(isolate, table, *key4)"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedHashMap_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let empty = Handle_OrderedHashMap::new_Tagged_OrderedHashMap(
            Tagged_OrderedHashMap::new_ReadOnly_OrderedHashMap(ro_roots.empty_ordered_hash_map()),
            isolate,
        );
        let mut map = empty;
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashTable_OrderedHashMap_2::EnsureCapacityForAdding_Handle(isolate, map).ToHandleChecked();
        let _cmp = CmpLTImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfBuckets(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < map->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == map->NumberOfElements()");
        let mut map = empty;
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::FindEntry(
                map.op_arrow().op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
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
            DirectHandle_Object::new_Smi_DirectHandle_Smi(key1),
            DirectHandle_Object::new_Smi_DirectHandle_Smi(value1),
        )
        .ToHandleChecked();
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashMap_2::NumberOfElements(
                map.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashMap_2::HasKey(
                isolate,
                map.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashMap::HasKey(isolate, *map, *key1)"
        );
        let mut map = empty;
        map = OrderedHashTable_OrderedHashMap_2::Clear(isolate, map);
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashMap::Rehash_Handle(isolate, map).ToHandleChecked();
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        map = OrderedHashTable_OrderedHashMap_2::Shrink_Handle(isolate, map);
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
        let mut map = empty;
        OrderedHashTable_OrderedHashMap_2::Delete(
            isolate,
            map.op_deref(),
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base),
        );
        TestEmptyOrderedHashTable_OrderedHashMap(isolate, factory, map);
    }
}

pub static OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_test_info_() {
    *OrderedHashTableTest_ZeroSizeOrderedHashMap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ccdd);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroSizeOrderedHashMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2219,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2219,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2219,
            ),
            unique_ptr_ccdd::release({
                *t_4.p() = make_unique_642d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_ZeroSizeOrderedHashMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedHashSet_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let key1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let value1 = DirectHandle_Smi::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(1), isolate);
        let empty = Handle_OrderedHashSet::new_Tagged_OrderedHashSet(
            Tagged_OrderedHashSet::new_ReadOnly_OrderedHashSet(ro_roots.empty_ordered_hash_set()),
            isolate,
        );
        let mut set = empty;
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        rt::check!(
            !OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"!OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashTable_OrderedHashSet_1::EnsureCapacityForAdding_Handle(isolate, set).ToHandleChecked();
        let _cmp = CmpLTImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < set->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == set->NumberOfElements()");
        let mut set = empty;
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::FindEntry(
                set.op_arrow().op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            )
            .is_not_found(),
            V8_Fatal,
            c"set->FindEntry(isolate, *key1).is_not_found()"
        );
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashSet::Add_Handle(isolate, set, DirectHandle_Object::new_Smi_DirectHandle_Smi(key1))
            .ToHandleChecked();
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedHashSet_1::NumberOfElements(
                set.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == set->NumberOfElements()");
        rt::check!(
            OrderedHashTable_OrderedHashSet_1::HasKey(
                isolate,
                set.op_deref(),
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base)
            ),
            V8_Fatal,
            c"OrderedHashSet::HasKey(isolate, *set, *key1)"
        );
        let mut set = empty;
        set = OrderedHashTable_OrderedHashSet_1::Clear(isolate, set);
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashSet::Rehash_Handle(isolate, set).ToHandleChecked();
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        set = OrderedHashTable_OrderedHashSet_1::Shrink_Handle(isolate, set);
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
        let mut set = empty;
        OrderedHashTable_OrderedHashSet_1::Delete(
            isolate,
            set.op_deref(),
            Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base),
        );
        TestEmptyOrderedHashTable_OrderedHashSet(isolate, factory, set);
    }
}

pub static OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_test_info_() {
    *OrderedHashTableTest_ZeroSizeOrderedHashSet_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e7c);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroSizeOrderedHashSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2293,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2293,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2293,
            ),
            unique_ptr_9e7c::release({
                *t_4.p() = make_unique_f2b6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_ZeroSizeOrderedHashSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test {
    pub base: TestWithNativeContext,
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) =
            &raw const OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let ro_roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let key1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"key1".as_ptr(), __size_: 4 },
        ));
        let value1 = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            Isolate::factory(isolate),
            string_view { __data_: c"value1".as_ptr(), __size_: 6 },
        ));
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        let empty = Handle_OrderedNameDictionary::new_Tagged_OrderedNameDictionary(
            Tagged_OrderedNameDictionary::new_ReadOnly_OrderedNameDictionary(
                ro_roots.empty_ordered_property_dictionary(),
            ),
            isolate,
        );
        let mut dict = empty;
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfBuckets(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfBuckets()");
        let _cmp = CmpEQImpl_i32_i32(
            0,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == dict->NumberOfElements()");
        rt::check!(
            !HasKey_Handle(isolate, dict, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
            V8_Fatal,
            c"!HasKey(isolate, dict, *key1)"
        );
        TestEmptyOrderedHashTable_OrderedNameDictionary(isolate, factory, dict);
        let mut dict = empty;
        rt::check!(
            OrderedNameDictionary::FindEntry_Isolate(
                dict.op_arrow().op_arrow(),
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)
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
            DirectHandle_Name::new_String__DirectHandle_String_(key1),
            DirectHandle_Object::new_String__DirectHandle_String_(value1),
            details,
        )
        .ToHandleChecked();
        let _cmp = CmpEQImpl_i32_i32(
            1,
            OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
                dict.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == dict->NumberOfElements()");
        rt::check!(
            HasKey_Handle(isolate, dict, Tagged_Object::new_TaggedImpl_1_usize(key1.op_deref().base.base)),
            V8_Fatal,
            c"HasKey(isolate, dict, *key1)"
        );
        let mut dict = empty;
        dict = OrderedNameDictionary::Rehash_Handle(isolate, dict, 0).ToHandleChecked();
        TestEmptyOrderedHashTable_OrderedNameDictionary(isolate, factory, dict);
        let mut dict = empty;
        dict = OrderedHashTable_OrderedNameDictionary_3::Shrink_Handle(isolate, dict);
        TestEmptyOrderedHashTable_OrderedNameDictionary(isolate, factory, dict);
    }
}

pub static OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_test_info_() {
    *OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cccc);
        string::ctor_0(t_1.p(), c"OrderedHashTableTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ZeroSizeOrderedNameDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2368,
                );
                t_2.live()
            },
            GetTypeId_TestWithNativeContext(),
            SuiteApiResolver_TestWithNativeContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2368,
            ),
            SuiteApiResolver_TestWithNativeContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/orderedhashtable-unittest.cc".as_ptr(),
                2368,
            ),
            unique_ptr_cccc::release({
                *t_4.p() = make_unique_80d5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl OrderedHashTableTest_ZeroSizeOrderedNameDictionary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }
}
