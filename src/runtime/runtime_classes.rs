// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-classes.cc

use crate::include::v8_maybe::{kNullMaybe, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::bit_field::{BitField_PromiseState_0_2, BitField_u32_2_29, base_kShift_185f4, base_kShift_e82a8};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    StoreOrigin, allocation_type, kRelaxedStore, kReleaseStore, kStartAtPrototype, kStartAtReceiver,
    new_js_object_type, store_origin,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::execution::arguments::{Arguments, Arguments_ChangeValueScope};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSPrototype, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_direct_handle_T_Isolate_ptr_140_b792d,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, TryCast_JSPrototype_Object_DirectHandle, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_b46eb,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    Dictionary, NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryShape,
};
use crate::src::objects::elements_kind::DICTIONARY_ELEMENTS;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsDescriptorArray, IsJSFunction, IsJSReceiver, IsOddball,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::literal_objects::ClassBoilerplate;
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{IsAccessCheckNeeded_Tagged_HeapObject, IsConstructor, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{IsNull, IsTheHole};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, property_constness, property_kind, property_location};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::union::{
    JSAny, Union_JSReceiver_Map_Tuple2_TheHole, Union_Smi_b316, Union_e133, internal_Union_e13b5,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;

pub unsafe fn Runtime_ThrowUnsupportedSuperError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowUnsupportedSuperError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowUnsupportedSuperError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError(Isolate::factory(isolate_2), message_template::kUnsupportedSuper)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowConstructorNonCallableError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowConstructorNonCallableError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowConstructorNonCallableError(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
        SharedFunctionInfo::Name(
            JSFunction::shared(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ),
        isolate,
    );
    let context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
        internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
            JSFunction::native_context(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        ),
        isolate,
    );
    let realm_type_error_function = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Context::GetNoCell(
                context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Context::TYPE_ERROR_FUNCTION_INDEX as i32,
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if String_::length(name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError_DirectHandle_JSFunction_MessageTemplate_1052(
                    Isolate::factory(isolate_2),
                    realm_type_error_function,
                    message_template::kAnonymousConstructorNonCallable,
                )
                .internal_op_deref_const_6bcd5()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let isolate_3 = isolate;
    Isolate::Throw(
        isolate_3,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewError_DirectHandle_JSFunction_MessageTemplate_T_1052::<String_>(
                Isolate::factory(isolate_3),
                realm_type_error_function,
                message_template::kConstructorNonCallable,
                name,
            )
            .internal_op_deref_const_6bcd5()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowStaticPrototypeError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowStaticPrototypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowStaticPrototypeError(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kStaticPrototype)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowSuperAlreadyCalledError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSuperAlreadyCalledError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSuperAlreadyCalledError(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError(Isolate::factory(isolate_2), message_template::kSuperAlreadyCalled)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowSuperNotCalled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSuperNotCalled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSuperNotCalled(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError(Isolate::factory(isolate_2), message_template::kSuperNotCalled)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn ThrowNotSuperConstructor(
    isolate: *mut Isolate,
    constructor: DirectHandle<Object>,
    function: DirectHandle<JSFunction>,
) -> Tagged_Object {
    let mut super_name: DirectHandle<String_> = if IsJSFunction(constructor.internal_op_deref_const_1a7e3()) {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
            SharedFunctionInfo::Name(
                JSFunction::shared(
                    internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
                        constructor,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                )
                .op_arrow(),
            ),
            isolate,
        )
    } else if IsOddball(constructor.internal_op_deref_const_1a7e3()) {
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_null_string_26a5c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        )
    } else {
        Object::NoSideEffectsToString(isolate, constructor)
    };
    // null constructor
    if String_::length(super_name.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
        super_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_null_string_26a5c(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    let function_name = Handle::<String_>::internal_new_T_Isolate_ptr_8d6f3(
        SharedFunctionInfo::Name(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ),
        isolate,
    );
    // anonymous class
    if String_::length(function_name.internal_op_arrow_const_e867b().op_arrow()) == 0 {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kNotSuperConstructorAnonymousClass,
                    super_name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let isolate_3 = isolate;
    Isolate::Throw(
        isolate_3,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_9a41(
                Isolate::factory(isolate_3),
                message_template::kNotSuperConstructor,
                super_name,
                function_name,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowNotSuperConstructor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ThrowNotSuperConstructor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowNotSuperConstructor(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let constructor = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(1));
    ThrowNotSuperConstructor(isolate, constructor, function)
}

pub unsafe fn KeyToName_NameDictionary(isolate: *mut Isolate, key: Handle<Object>) -> Handle<Name> {
    internal_Cast_T_SourceLocation_520_d4b93::<Object, Name>(key, SourceLocation::CurrentIfDebug())
}

pub unsafe fn KeyToName_NumberDictionary(isolate: *mut Isolate, key: Handle<Object>) -> Handle<Name> {
    Handle::<Name>::new_T_172::<String_>(
        FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle::<Object>::internal_new_T_674_f08ef(key),
            number_cache_mode::kBoth,
        ),
    )
}

/// Gets |index|'th argument which may be a class constructor object, a class
/// prototype object or a class method. In the latter case the following
/// post-processing may be required:
/// 1) set method's name to a concatenation of |name_prefix| and |key| if the
///    method's shared function info indicates that method does not have a
///    shared name.
pub unsafe fn GetMethodAndSetName_NameDictionary(
    isolate: *mut Isolate,
    args: *mut Arguments<0>,
    index: Tagged_Smi,
    name_prefix: DirectHandle<String_>,
    key: Handle<Object>,
) -> MaybeDirectHandle<Object> {
    let int_index = index.value();
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::kFirstDynamicArgumentIndex as i32 {
        return MaybeDirectHandle::<Object>::new_T_263::<Object>((*args).at::<Object>(int_index));
    }
    let method = DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*args).at::<JSFunction>(int_index));
    if !SharedFunctionInfo::HasSharedName(
        JSFunction::shared(method.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) {
        // TODO(ishell): method does not have a shared name at this point only if
        // the key is a computed property name. However, the bytecode generator
        // explicitly generates ToName bytecodes to ensure that the computed
        // property name is properly converted to Name. So, we can actually be smart
        // here and avoid converting Smi keys back to Name.
        let name = DirectHandle::<Name>::internal_new_T_674_f08ef(KeyToName_NameDictionary(isolate, key));
        if !JSFunction::SetName(isolate, method, name, name_prefix) {
            return MaybeDirectHandle::<Object>::new();
        }
    }
    MaybeDirectHandle::<Object>::new_T_259::<JSFunction>(method)
}

pub unsafe fn GetMethodAndSetName_NumberDictionary(
    isolate: *mut Isolate,
    args: *mut Arguments<0>,
    index: Tagged_Smi,
    name_prefix: DirectHandle<String_>,
    key: Handle<Object>,
) -> MaybeDirectHandle<Object> {
    let int_index = index.value();
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::kFirstDynamicArgumentIndex as i32 {
        return MaybeDirectHandle::<Object>::new_T_263::<Object>((*args).at::<Object>(int_index));
    }
    let method = DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*args).at::<JSFunction>(int_index));
    if !SharedFunctionInfo::HasSharedName(
        JSFunction::shared(method.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
    ) {
        // TODO(ishell): method does not have a shared name at this point only if
        // the key is a computed property name. However, the bytecode generator
        // explicitly generates ToName bytecodes to ensure that the computed
        // property name is properly converted to Name. So, we can actually be smart
        // here and avoid converting Smi keys back to Name.
        let name = DirectHandle::<Name>::internal_new_T_674_f08ef(KeyToName_NumberDictionary(isolate, key));
        if !JSFunction::SetName(isolate, method, name, name_prefix) {
            return MaybeDirectHandle::<Object>::new();
        }
    }
    MaybeDirectHandle::<Object>::new_T_259::<JSFunction>(method)
}

/// Gets |index|'th argument which may be a class constructor object, a class
/// prototype object or a class method.
/// This is a simplified version of GetMethodAndSetName()
/// function above that is used when it's guaranteed that the method has
/// shared name.
pub unsafe fn GetMethodWithSharedName(
    isolate: *mut Isolate,
    args: *mut Arguments<0>,
    index: Tagged_Object,
) -> Tagged_Object {
    let int_index = Smi::ToInt(index);
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::kFirstDynamicArgumentIndex as i32 {
        return (*args).op_index(int_index);
    }
    let method = DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*args).at::<JSFunction>(int_index));
    Tagged_Object::new_TaggedImpl_1_usize(method.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn ShallowCopyDictionaryTemplate_NameDictionary(
    isolate: *mut Isolate,
    dictionary_template: DirectHandle<NameDictionary>,
) -> Handle<NameDictionary> {
    let dictionary = Dictionary::<NameDictionary, NameDictionaryShape>::ShallowCopy(
        isolate,
        dictionary_template,
        allocation_type::kYoung,
    );
    // Clone all AccessorPairs in the dictionary.
    let mut range_1 =
        HashTableBase::IterateEntries(dictionary.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let value = Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
            { NameDictionary::kEntryValueIndex },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut Dictionary<NameDictionary, NameDictionaryShape>,
            i,
        );
        if IsAccessorPair(value) {
            let mut pair = DirectHandle::<AccessorPair>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            pair = AccessorPair::Copy_(isolate, pair);
            Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                { NameDictionary::kEntryValueIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(pair.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    dictionary
}

pub unsafe fn ShallowCopyDictionaryTemplate_NumberDictionary(
    isolate: *mut Isolate,
    dictionary_template: DirectHandle<NumberDictionary>,
) -> Handle<NumberDictionary> {
    let dictionary = Dictionary::<NumberDictionary, NumberDictionaryShape>::ShallowCopy_DirectHandle_NumberDictionary(
        isolate,
        dictionary_template,
        allocation_type::kYoung,
    );
    // Clone all AccessorPairs in the dictionary.
    let mut range_1 =
        HashTableBase::IterateEntries(dictionary.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let value = Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAt::<
            { NumberDictionary::kEntryValueIndex },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
        >(
            dictionary.internal_op_arrow_const_e867b().op_arrow()
                as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
            i,
        );
        if IsAccessorPair(value) {
            let mut pair = DirectHandle::<AccessorPair>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            pair = AccessorPair::Copy_(isolate, pair);
            Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                { NumberDictionary::kEntryValueIndex },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
            >(
                dictionary.internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(pair.internal_op_deref_const_6bcd5().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    dictionary
}

pub unsafe fn SubstituteValues_NameDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle<NameDictionary>,
    args: *mut Arguments<0>,
) -> bool {
    // Replace all indices with proper methods.
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = HashTableBase::IterateEntries(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    );
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let maybe_key = HashTable::<NameDictionary, NameDictionaryShape>::KeyAt::<
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut HashTable<NameDictionary, NameDictionaryShape>,
                i,
            );
            if !HashTable::<NameDictionary, NameDictionaryShape>::IsKey(roots, maybe_key) {
                break 'next;
            }
            let key = Handle::<Object>::new_Tagged_Object_Isolate_ptr(maybe_key, isolate);
            let value = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    i,
                ),
                isolate,
            );
            if IsAccessorPair(value.internal_op_deref_const_2e33d()) {
                let pair = internal_Cast_T_SourceLocation_520_d4b93::<Object, AccessorPair>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut tmp = AccessorPair::getter(pair.internal_op_arrow_const_e867b().op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    let mut result = DirectHandle::<Object>::new();
                    if !GetMethodAndSetName_NameDictionary(
                        isolate,
                        args,
                        Cast_Smi_Object_Tagged(tmp, SourceLocation::CurrentIfDebug()),
                        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_get_string_1626c(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                        key,
                    )
                    .internal_To_T_const_289_0bbc7(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_getter(
                        pair.internal_op_arrow_const_e867b().op_arrow(),
                        result.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
                tmp = AccessorPair::setter(pair.internal_op_arrow_const_e867b().op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    let mut result = DirectHandle::<Object>::new();
                    if !GetMethodAndSetName_NameDictionary(
                        isolate,
                        args,
                        Cast_Smi_Object_Tagged(tmp, SourceLocation::CurrentIfDebug()),
                        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_set_string_62e8c(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                        key,
                    )
                    .internal_To_T_const_289_0bbc7(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_setter(
                        pair.internal_op_arrow_const_e867b().op_arrow(),
                        result.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            } else if IsSmi_Tagged_Object(value.internal_op_deref_const_2e33d()) {
                let mut result = DirectHandle::<Object>::new();
                if !GetMethodAndSetName_NameDictionary(
                    isolate,
                    args,
                    Cast_Smi_Object_Tagged(value.internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()),
                    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_empty_string_2ea47(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    key,
                )
                .internal_To_T_const_289_0bbc7(&raw mut result)
                {
                    return false;
                }
                Dictionary::<NameDictionary, NameDictionaryShape>::ValueAtPut::<
                    { NameDictionary::kEntryValueIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    i,
                    result.internal_op_deref_const_1a7e3(),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn SubstituteValues_NumberDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle<NumberDictionary>,
    args: *mut Arguments<0>,
) -> bool {
    // Replace all indices with proper methods.
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = HashTableBase::IterateEntries(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    );
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let maybe_key = HashTable::<NumberDictionary, NumberDictionaryShape>::KeyAt::<
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
            >(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut HashTable<NumberDictionary, NumberDictionaryShape>,
                i,
            );
            if !HashTable::<NumberDictionary, NumberDictionaryShape>::IsKey(roots, maybe_key) {
                break 'next;
            }
            let key = Handle::<Object>::new_Tagged_Object_Isolate_ptr(maybe_key, isolate);
            let value = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAt::<
                    { NumberDictionary::kEntryValueIndex },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                >(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                    i,
                ),
                isolate,
            );
            if IsAccessorPair(value.internal_op_deref_const_2e33d()) {
                let pair = internal_Cast_T_SourceLocation_520_d4b93::<Object, AccessorPair>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut tmp = AccessorPair::getter(pair.internal_op_arrow_const_e867b().op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    let mut result = DirectHandle::<Object>::new();
                    if !GetMethodAndSetName_NumberDictionary(
                        isolate,
                        args,
                        Cast_Smi_Object_Tagged(tmp, SourceLocation::CurrentIfDebug()),
                        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_get_string_1626c(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                        key,
                    )
                    .internal_To_T_const_289_0bbc7(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_getter(
                        pair.internal_op_arrow_const_e867b().op_arrow(),
                        result.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
                tmp = AccessorPair::setter(pair.internal_op_arrow_const_e867b().op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    let mut result = DirectHandle::<Object>::new();
                    if !GetMethodAndSetName_NumberDictionary(
                        isolate,
                        args,
                        Cast_Smi_Object_Tagged(tmp, SourceLocation::CurrentIfDebug()),
                        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                            FactoryBase::<Factory>::internal_set_string_62e8c(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        ),
                        key,
                    )
                    .internal_To_T_const_289_0bbc7(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_setter(
                        pair.internal_op_arrow_const_e867b().op_arrow(),
                        result.internal_op_deref_const_1a7e3(),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            } else if IsSmi_Tagged_Object(value.internal_op_deref_const_2e33d()) {
                let mut result = DirectHandle::<Object>::new();
                if !GetMethodAndSetName_NumberDictionary(
                    isolate,
                    args,
                    Cast_Smi_Object_Tagged(value.internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()),
                    DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                        FactoryBase::<Factory>::internal_empty_string_2ea47(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                    key,
                )
                .internal_To_T_const_289_0bbc7(&raw mut result)
                {
                    return false;
                }
                Dictionary::<NumberDictionary, NumberDictionaryShape>::ValueAtPut::<
                    { NumberDictionary::kEntryValueIndex },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kEntrySize_55820 },
                    { HashTable::<NumberDictionary, NumberDictionaryShape>::internal_kElementsStartIndex_d9bd7 },
                >(
                    dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut Dictionary<NumberDictionary, NumberDictionaryShape>,
                    i,
                    result.internal_op_deref_const_1a7e3(),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    true
}

pub unsafe fn UpdateProtectors_NameDictionary(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSObject>,
    properties_dictionary: DirectHandle<NameDictionary>,
) {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = HashTableBase::IterateEntries(
        properties_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase,
    );
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let maybe_key = HashTable::<NameDictionary, NameDictionaryShape>::KeyAt::<
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                properties_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut HashTable<NameDictionary, NameDictionaryShape>,
                i,
            );
            if !HashTable::<NameDictionary, NameDictionaryShape>::IsKey(roots, maybe_key) {
                break 'next;
            }
            let name = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                    maybe_key,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            LookupIterator::UpdateProtector_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::new_T_669::<JSObject>(receiver),
                name,
                MaybeDirectHandle::<Object>::new(),
                MaybeDirectHandle::<Object>::new(),
            );
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn UpdateProtectors(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSObject>,
    properties_template: DirectHandle<DescriptorArray>,
) {
    let nof_descriptors = DescriptorArray::number_of_descriptors(
        properties_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ) as i32;
    let mut range_1 = InternalIndex_Range::new(nof_descriptors as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let name = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
            DescriptorArray::GetKey(properties_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
            isolate,
        );
        LookupIterator::UpdateProtector_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(receiver),
            name,
            MaybeDirectHandle::<Object>::new(),
            MaybeDirectHandle::<Object>::new(),
        );
        InternalIndex::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn AddDescriptorsByTemplate(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    descriptors_template: DirectHandle<DescriptorArray>,
    elements_dictionary_template: DirectHandle<NumberDictionary>,
    receiver: DirectHandle<JSObject>,
    args: *mut Arguments<0>,
) -> bool {
    let nof_descriptors = DescriptorArray::number_of_descriptors(
        descriptors_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    ) as i32;
    let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_674_f08ef(DescriptorArray::Allocate_Isolate(
        isolate,
        nof_descriptors,
        0,
        allocation_type::kYoung,
    ));
    let elements_dictionary: DirectHandle<NumberDictionary> = if elements_dictionary_template
        .internal_op_deref_const_6bcd5()
        .base
        .base
        .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_slow_element_dictionary().base.base.base)
    {
        elements_dictionary_template
    } else {
        DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(ShallowCopyDictionaryTemplate_NumberDictionary(
            isolate,
            elements_dictionary_template,
        ))
    };
    // Count the number of properties that must be in the instance and
    // create the property array to hold the constants.
    let mut count: u32 = 0;
    let mut range_1 = InternalIndex_Range::new(nof_descriptors as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let mut details =
            DescriptorArray::GetDetails(descriptors_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
        if details.location() == property_location::kDescriptor && details.kind() == property_kind::kData {
            count = count.wrapping_add(1);
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    let property_array = Factory::NewPropertyArray(Isolate::factory(isolate), count, allocation_type::kYoung);
    // Read values from |descriptors_template| and store possibly post-processed
    // values into "instantiated" |descriptors| array.
    let mut field_index: i32 = 0;
    let in_object_field_count = Map::GetInObjectProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut range_2 = InternalIndex_Range::new(nof_descriptors as usize);
    let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
    let end_2 = InternalIndex_Range::end(&raw mut range_2);
    while begin_2.op_ne(end_2) {
        let i = InternalIndex::op_deref(&raw mut begin_2);
        let mut value = DescriptorArray::GetStrongValue(
            descriptors_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            i,
        );
        if IsAccessorPair(value) {
            let pair = AccessorPair::Copy_(
                isolate,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AccessorPair>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
            );
            Tagged_Object::op_assign(&raw mut value, pair.internal_op_deref_const_6bcd5().base.base);
        }
        let name =
            DescriptorArray::GetKey(descriptors_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
        // TODO(v8:5799): consider adding a ClassBoilerplate flag
        // "has_interesting_properties".
        if Name::IsInteresting(name.op_arrow(), isolate) {
            Map::set_may_have_interesting_properties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        }
        let mut details =
            DescriptorArray::GetDetails(descriptors_template.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
        if details.location() == property_location::kDescriptor {
            if details.kind() == property_kind::kData {
                if IsSmi_Tagged_Object(value) {
                    value = GetMethodWithSharedName(isolate, args, value);
                }
                details = details.CopyWithRepresentation(Object::OptimalRepresentation(value));
            } else if IsAccessorPair(value) {
                let pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                );
                let mut tmp = AccessorPair::getter(pair.op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    AccessorPair::set_getter(
                        pair.op_arrow(),
                        GetMethodWithSharedName(isolate, args, tmp),
                        UPDATE_WRITE_BARRIER,
                    );
                }
                tmp = AccessorPair::setter(pair.op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    AccessorPair::set_setter(
                        pair.op_arrow(),
                        GetMethodWithSharedName(isolate, args, tmp),
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if details.location() == property_location::kDescriptor && details.kind() == property_kind::kData {
            let is_inobject = field_index < in_object_field_count;
            let field_offset: i32 = if is_inobject {
                Map::GetInObjectPropertyOffset(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), field_index)
            } else {
                TaggedArrayBase_FixedArray_Object::internal_OffsetOfElementAt_i32_c9049(
                    field_index.wrapping_sub(in_object_field_count),
                )
            };
            details = PropertyDetails::internal_new_PropertyKind_PropertyAttributes_PropertyLocatio_a1a6b(
                details.kind(),
                details.attributes(),
                property_location::kField,
                property_constness::kConst,
                details.representation(),
                field_offset,
                is_inobject,
            )
            .set_pointer(details.pointer());
            PropertyArray::set(
                property_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                field_index,
                value,
            );
            field_index = field_index.wrapping_add(1);
            DescriptorArray::Set_Tagged_Name(
                descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
                name,
                Tagged_MaybeObject::new_FieldType(FieldType::Any()),
                details,
            );
        } else {
            DescriptorArray::Set_Tagged_Name(
                descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
                name,
                Tagged_MaybeObject::internal_new_Object_Tagged_Object_674_8c075(value),
                details,
            );
        }
        InternalIndex::op_inc(&raw mut begin_2);
    }
    UpdateProtectors(isolate, receiver, descriptors_template);
    Map::InitializeDescriptors(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        descriptors.internal_op_deref_const_6bcd5(),
    );
    if HashTableBase::NumberOfElements(
        elements_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    ) > 0
    {
        if !SubstituteValues_NumberDictionary(isolate, elements_dictionary, args) {
            return false;
        }
        Map::set_elements_kind(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), DICTIONARY_ELEMENTS);
    }
    if count > 0 {
        Map::SetOutOfObjectUnusedPropertyFields(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
    }
    // Atomically commit the changes.
    HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
        receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
        isolate,
        map.internal_op_deref_const_6bcd5(),
        kReleaseStore,
    );
    if HashTableBase::NumberOfElements(
        elements_dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    ) > 0
    {
        JSObject::set_elements(
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<NumberDictionary>(
                elements_dictionary.internal_op_deref_const_6bcd5(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
    if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut PropertyArray::length(
        property_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )) > 0
    {
        JSReceiver::SetProperties(
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
            internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<PropertyArray>(
                property_array.internal_op_deref_const_6bcd5(),
            ),
        );
    }
    true
}

pub unsafe fn AddDescriptorsByTemplate_NameDictionary(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    properties_dictionary_template: DirectHandle<NameDictionary>,
    elements_dictionary_template: DirectHandle<NumberDictionary>,
    computed_properties: DirectHandle<FixedArray>,
    receiver: DirectHandle<JSObject>,
    args: *mut Arguments<0>,
) -> bool {
    let computed_properties_length =
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            computed_properties.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
    // Shallow-copy properties template.
    let properties_dictionary = ShallowCopyDictionaryTemplate_NameDictionary(isolate, properties_dictionary_template);
    let elements_dictionary = ShallowCopyDictionaryTemplate_NumberDictionary(isolate, elements_dictionary_template);
    // Merge computed properties with properties and elements dictionary
    // templates.
    for i in 0..computed_properties_length {
        let flags = Smi::ToInt(TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
            computed_properties.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *const TaggedArrayBase_FixedArray_Object,
            i,
        ));
        let value_kind = BitField_PromiseState_0_2::base_decode_u32_f0a0f::<
            { BitField_PromiseState_0_2::base_kMask_a891e },
            { base_kShift_185f4 },
        >(flags as u32);
        let key_index = BitField_u32_2_29::base_decode_u32_f0a0f::<
            { BitField_u32_2_29::base_kMask_80ef9 },
            { base_kShift_e82a8 },
        >(flags as u32) as i32;
        let value = Smi::FromInt(key_index.wrapping_add(1)); // Value follows name.
        let key = (*args).at::<Object>(key_index);
        let mut element: u32 = 0;
        let mut name = internal_Cast_T_SourceLocation_520_d4b93::<Object, Name>(key, SourceLocation::CurrentIfDebug());
        if Name::AsArrayIndex(name.internal_op_arrow_const_e867b().op_arrow(), &raw mut element) {
            ClassBoilerplate::AddToElementsTemplate_Isolate(
                isolate,
                elements_dictionary,
                element,
                key_index,
                value_kind,
                value,
            );
        } else {
            name = Factory::InternalizeName_Name(Isolate::factory(isolate), name);
            ClassBoilerplate::AddToPropertiesTemplate_Isolate_NameDictionary(
                isolate,
                properties_dictionary,
                name,
                key_index,
                value_kind,
                value,
            );
            if Name::IsInteresting(name.internal_op_arrow_const_e867b().op_arrow(), isolate) {
                // TODO(pthier): Add flags to swiss dictionaries.
                NameDictionary::set_may_have_interesting_properties(
                    properties_dictionary.internal_op_arrow_const_e867b().op_arrow(),
                    true,
                );
            }
        }
    }
    // Replace all indices with proper methods.
    if !SubstituteValues_NameDictionary(
        isolate,
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(properties_dictionary),
        args,
    ) {
        return false;
    }
    UpdateProtectors_NameDictionary(
        isolate,
        receiver,
        DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(properties_dictionary),
    );
    if HashTableBase::NumberOfElements(
        elements_dictionary.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    ) > 0
    {
        if !SubstituteValues_NumberDictionary(
            isolate,
            DirectHandle::<NumberDictionary>::internal_new_T_674_f08ef(elements_dictionary),
            args,
        ) {
            return false;
        }
        Map::set_elements_kind(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), DICTIONARY_ELEMENTS);
    }
    // Atomically commit the changes.
    HeapObject::set_map_T_Tagged_Map_ReleaseStoreTag_34::<Isolate>(
        receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
        isolate,
        map.internal_op_deref_const_6bcd5(),
        kReleaseStore,
    );
    JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
        receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
        internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<NameDictionary>(
            properties_dictionary.internal_op_deref_const_a21ff(),
        ),
        kRelaxedStore,
        UPDATE_WRITE_BARRIER,
    );
    if HashTableBase::NumberOfElements(
        elements_dictionary.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    ) > 0
    {
        JSObject::set_elements(
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<FixedArrayBase, Tagged_HeapObject>::internal_new_T_768_2b277::<NumberDictionary>(
                elements_dictionary.internal_op_deref_const_a21ff(),
            ),
            UPDATE_WRITE_BARRIER,
        );
    }
    true
}

pub unsafe fn CreateClassPrototype(isolate: *mut Isolate) -> DirectHandle<JSObject> {
    // For constant tracking we want to avoid the hassle of handling
    // in-object properties, so create a map with no in-object
    // properties.

    // TODO(ishell) Support caching of zero in-object properties map
    // by ObjectLiteralMapFromCache().
    let map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
        Isolate::factory(isolate),
        map,
        allocation_type::kYoung,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ))
}

pub unsafe fn InitClassPrototype(
    isolate: *mut Isolate,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    prototype: DirectHandle<JSObject>,
    prototype_parent: DirectHandle_JSPrototype,
    constructor: DirectHandle<JSFunction>,
    args: *mut Arguments<0>,
) -> bool {
    let mut map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyDropDescriptors(isolate, map));
    Map::set_is_prototype_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
    Map::SetPrototype(isolate, map, prototype_parent, true);
    Isolate::UpdateProtectorsOnSetPrototype(
        isolate,
        prototype,
        DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(prototype_parent),
    );
    JSFunction::set_prototype_or_initial_map(
        constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        internal_Tagged_351e1::<Union_JSReceiver_Map_Tuple2_TheHole, Tagged_HeapObject>::internal_new_T_674_418ab::<
            JSObject,
        >(prototype.internal_op_deref_const_6bcd5()),
        kReleaseStore,
        UPDATE_WRITE_BARRIER,
    );
    Map::SetConstructor(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(constructor.internal_op_deref_const_6bcd5().base.base),
        UPDATE_WRITE_BARRIER,
    );
    let computed_properties = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
        ClassBoilerplate::instance_computed_properties(
            class_boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        isolate,
    );
    let elements_dictionary_template = DirectHandle::<NumberDictionary>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<NumberDictionary>(
            ClassBoilerplate::instance_elements_template(
                class_boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let properties_template = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        ClassBoilerplate::instance_properties_template(
            class_boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        isolate,
    );
    if IsDescriptorArray(properties_template.internal_op_deref_const_2e33d()) {
        let descriptors_template = internal_Cast_T_SourceLocation_520_d4b93::<Object, DescriptorArray>(
            properties_template,
            SourceLocation::CurrentIfDebug(),
        );
        // The size of the prototype object is known at this point.
        // So we can create it now and then add the rest instance methods to the
        // map.
        AddDescriptorsByTemplate(
            isolate,
            map,
            DirectHandle::<DescriptorArray>::internal_new_T_674_f08ef(descriptors_template),
            elements_dictionary_template,
            prototype,
            args,
        )
    } else {
        Map::set_is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Map::set_is_migration_target(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
        Map::set_may_have_interesting_properties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Map::set_construction_counter(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), Map::kNoSlackTracking);
        let properties_dictionary_template =
            DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                NameDictionary,
            >(
                properties_template,
                SourceLocation::CurrentIfDebug(),
            ));
        AddDescriptorsByTemplate_NameDictionary(
            isolate,
            map,
            properties_dictionary_template,
            elements_dictionary_template,
            computed_properties,
            prototype,
            args,
        )
    }
}

pub unsafe fn InitClassConstructor(
    isolate: *mut Isolate,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    constructor_parent: DirectHandle_JSPrototype,
    constructor: DirectHandle<JSFunction>,
    args: *mut Arguments<0>,
) -> bool {
    let mut map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyDropDescriptors(isolate, map));
    if !constructor_parent.is_null() {
        // Set map's prototype without enabling prototype setup mode for superclass
        // because it does not make sense.
        Map::SetPrototype(isolate, map, constructor_parent, false);
        // Ensure that setup mode will never be enabled for superclass.
        JSObject::MakePrototypesFast(
            DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<JSReceiver, Null>>(constructor_parent),
            kStartAtReceiver,
            isolate,
        );
    }
    let elements_dictionary_template = DirectHandle::<NumberDictionary>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<NumberDictionary>(
            ClassBoilerplate::static_elements_template(
                class_boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let computed_properties = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
        ClassBoilerplate::static_computed_properties(
            class_boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        isolate,
    );
    let properties_template = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        ClassBoilerplate::static_properties_template(
            class_boilerplate.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ),
        isolate,
    );
    if IsDescriptorArray(properties_template.internal_op_deref_const_2e33d()) {
        let descriptors_template = internal_Cast_T_SourceLocation_520_d4b93::<Object, DescriptorArray>(
            properties_template,
            SourceLocation::CurrentIfDebug(),
        );
        AddDescriptorsByTemplate(
            isolate,
            map,
            DirectHandle::<DescriptorArray>::internal_new_T_674_f08ef(descriptors_template),
            elements_dictionary_template,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(constructor),
            args,
        )
    } else {
        Map::set_is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Map::InitializeDescriptors(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<DescriptorArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<DescriptorArray>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_descriptor_array(),
            ),
        );
        Map::set_is_migration_target(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), false);
        Map::set_may_have_interesting_properties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
        Map::set_construction_counter(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), Map::kNoSlackTracking);
        let properties_dictionary_template =
            DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Object,
                NameDictionary,
            >(
                properties_template,
                SourceLocation::CurrentIfDebug(),
            ));
        AddDescriptorsByTemplate_NameDictionary(
            isolate,
            map,
            properties_dictionary_template,
            elements_dictionary_template,
            computed_properties,
            DirectHandle::<JSObject>::new_T_669::<JSFunction>(constructor),
            args,
        )
    }
}

pub unsafe fn DefineClass(
    isolate: *mut Isolate,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    super_class: DirectHandle<Object>,
    constructor: DirectHandle<JSFunction>,
    args: *mut Arguments<0>,
) -> MaybeDirectHandle<Object> {
    let mut prototype_parent = DirectHandle_JSPrototype::new();
    let mut constructor_parent = DirectHandle_JSPrototype::new();
    if IsTheHole(super_class.internal_op_deref_const_1a7e3()) {
        prototype_parent =
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSObject>(Isolate::initial_object_prototype(isolate));
    } else if IsNull(super_class.internal_op_deref_const_1a7e3()) {
        prototype_parent = DirectHandle_JSPrototype::internal_new_T_674_84c5b::<Null>(
            FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    } else if IsConstructor(super_class.internal_op_deref_const_1a7e3()) {
        let mut maybe_prototype_parent = DirectHandle::<Object>::new();
        if !Runtime::GetObjectProperty(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSAny>(super_class, SourceLocation::CurrentIfDebug()),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_prototype_string_dca74(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            DirectHandle::<JSAny>::new(),
            std::ptr::null_mut::<bool>(),
        )
        .internal_To_T_const_289_0bbc7(&raw mut maybe_prototype_parent)
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if !TryCast_JSPrototype_Object_DirectHandle(maybe_prototype_parent, &raw mut prototype_parent) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                        Isolate::factory(isolate_2),
                        message_template::kPrototypeParentNotAnObject,
                        maybe_prototype_parent,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        // Create new handle to avoid |constructor_parent| corruption because of
        // |super_class| handle value overwriting via storing to
        // args[ClassBoilerplate::kPrototypeArgumentIndex] below.
        constructor_parent = internal_direct_handle_T_Isolate_ptr_140_b792d::<internal_Union_e13b5<JSReceiver, Null>>(
            internal_Cast_Tagged_Object_SourceLocation_520_b46eb::<internal_Union_e13b5<JSReceiver, Null>>(
                super_class.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
    } else {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_3),
                    message_template::kExtendsValueNotConstructor,
                    super_class,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    let prototype = CreateClassPrototype(isolate);
    // Temporarily change ClassBoilerplate::kPrototypeArgumentIndex for the
    // subsequent calls, but use a scope to make sure to change it back before
    // returning, to not corrupt the caller's argument frame (in particular, for
    // the interpreter, to not clobber the register frame).
    let _set_prototype_value_scope = rt::scoped(Arguments_ChangeValueScope::<0>::new(
        isolate,
        args,
        ClassBoilerplate::kPrototypeArgumentIndex as i32,
        Tagged_Object::new_TaggedImpl_1_usize(prototype.internal_op_deref_const_6bcd5().base.base),
    ));
    if !InitClassConstructor(isolate, class_boilerplate, constructor_parent, constructor, args)
        || !InitClassPrototype(isolate, class_boilerplate, prototype, prototype_parent, constructor, args)
    {
        return MaybeDirectHandle::<Object>::new();
    }
    if (*v8_flags.p()).log_maps.to_bool() {
        let empty_map = DirectHandle::<Map>::new();
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapEvent(
                Isolate::v8_file_logger(isolate),
                c"InitialMap".as_ptr(),
                empty_map,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(
                        constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                    ),
                    isolate,
                ),
                c"init class constructor".as_ptr(),
                DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<String_>(SharedFunctionInfo::DebugName(
                    isolate,
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<SharedFunctionInfo>(
                        JSFunction::shared(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    ),
                    StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
                )),
            );
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapEvent(
                Isolate::v8_file_logger(isolate),
                c"InitialMap".as_ptr(),
                empty_map,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(
                        prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                    ),
                    isolate,
                ),
                c"init class prototype".as_ptr(),
                DirectHandle::<HeapObject>::new(),
            );
        }
    }
    MaybeDirectHandle::<Object>::new_T_259::<JSObject>(prototype)
}

pub unsafe fn Runtime_DefineClass(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineClass(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineClass(mut args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let class_boilerplate = DirectHandle::<ClassBoilerplate>::internal_new_T_674_f08ef(args.at::<ClassBoilerplate>(0));
    let constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(1));
    let super_class = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !DefineClass(isolate, class_boilerplate, super_class, constructor, &raw mut args)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub type SuperMode = i32;
pub mod super_mode {
    pub const kLoad: i32 = 0;
    pub const kStore: i32 = 1;
}

pub unsafe fn GetSuperHolder(
    isolate: *mut Isolate,
    home_object_proto: DirectHandle<Object>,
    mode: SuperMode,
    key: *mut PropertyKey,
) -> MaybeDirectHandle<JSReceiver> {
    if !IsJSReceiver(home_object_proto.internal_op_deref_const_1a7e3()) {
        let message: MessageTemplate = if mode == super_mode::kLoad {
            message_template::kNonObjectPropertyLoadWithProperty
        } else {
            message_template::kNonObjectPropertyStoreWithProperty
        };
        let name = PropertyKey::GetName(key, isolate);
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_MessageTemplate_DirectHandle_Object_T_1094::<Name>(
                    Isolate::factory(isolate_2),
                    message,
                    home_object_proto,
                    name,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(internal_Cast_T_SourceLocation_520_cef79::<
        Object,
        JSReceiver,
    >(home_object_proto, SourceLocation::CurrentIfDebug()))
}

pub unsafe fn LoadFromSuper(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny>,
    home_object_proto: DirectHandle<Object>,
    key: *mut PropertyKey,
) -> MaybeDirectHandle<Object> {
    let mut holder = DirectHandle::<JSReceiver>::new();
    if !GetSuperHolder(isolate, home_object_proto, super_mode::kLoad, key)
        .internal_To_T_const_289_0bbc7(&raw mut holder)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        it,
        isolate,
        receiver,
        *key,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(holder),
        LookupIterator::DEFAULT,
    );
    let mut result = DirectHandle::<Object>::new();
    if !Object::GetProperty(it, false).internal_To_T_const_85_50569(&raw mut result) {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<Object>::new_T_259::<Object>(result)
}

pub unsafe fn GetHomeObjectPrototype(
    isolate: *mut Isolate,
    home_object: DirectHandle<JSObject>,
) -> MaybeDirectHandle<Object> {
    if IsAccessCheckNeeded_Tagged_HeapObject(home_object.internal_op_deref_const_6bcd5().base)
        && !Isolate::MayAccess(
            isolate,
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context(isolate)),
            home_object,
        )
    {
        if Isolate::ReportFailedAccessCheck(isolate, home_object).IsEmpty() {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    rt::local!(iter, PrototypeIterator);
    PrototypeIterator::ctor_DirectHandle_JSReceiver(
        iter,
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(home_object),
        kStartAtPrototype,
        PrototypeIterator::END_AT_NULL,
    );
    MaybeDirectHandle::<Object>::new_T_259::<internal_Union_e13b5<JSReceiver, Null>>(
        PrototypeIterator::GetCurrent_PrototypeIterator_ref::<internal_Union_e13b5<JSReceiver, Null>>(iter),
    )
}

pub unsafe fn Runtime_LoadFromSuper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadFromSuper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadFromSuper(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let home_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(1));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(2));
    let mut home_object_proto = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !GetHomeObjectPrototype(isolate, home_object).internal_To_T_const_289_0bbc7(&raw mut home_object_proto) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    rt::local!(key, PropertyKey);
    PropertyKey::ctor_DirectHandle(key, isolate, name);
    let mut result = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !LoadFromSuper(isolate, receiver, home_object_proto, key).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_LoadKeyedFromSuper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadKeyedFromSuper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadKeyedFromSuper(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let home_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(1));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut home_object_proto = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !GetHomeObjectPrototype(isolate, home_object).internal_To_T_const_289_0bbc7(&raw mut home_object_proto) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut success = false;
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !LoadFromSuper(isolate, receiver, home_object_proto, lookup_key).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn StoreToSuper(
    isolate: *mut Isolate,
    home_object_proto: DirectHandle<Object>,
    receiver: DirectHandle<JSAny>,
    key: *mut PropertyKey,
    value: DirectHandle<Object>,
    store_origin: StoreOrigin,
) -> MaybeDirectHandle<Object> {
    let mut holder = DirectHandle::<JSReceiver>::new();
    if !GetSuperHolder(isolate, home_object_proto, super_mode::kStore, key)
        .internal_To_T_const_289_0bbc7(&raw mut holder)
    {
        return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
    }
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        it,
        isolate,
        receiver,
        *key,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(holder),
        LookupIterator::DEFAULT,
    );
    if Object::SetSuperProperty(it, value, store_origin, v8_Nothing_135_f3b17()).v8_IsEmpty_const_ccf13() {
        return MaybeDirectHandle::<Object>::new();
    }
    MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
}

pub unsafe fn Runtime_StoreToSuper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreToSuper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreToSuper(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let home_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(1));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(2));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
    let mut home_object_proto = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !GetHomeObjectPrototype(isolate, home_object).internal_To_T_const_289_0bbc7(&raw mut home_object_proto) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    rt::local!(key, PropertyKey);
    PropertyKey::ctor_DirectHandle(key, isolate, name);
    let mut result = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !StoreToSuper(isolate, home_object_proto, receiver, key, value, store_origin::kNamed)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_StoreKeyedToSuper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StoreKeyedToSuper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreKeyedToSuper(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let home_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(1));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
    let mut home_object_proto = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !GetHomeObjectPrototype(isolate, home_object).internal_To_T_const_289_0bbc7(&raw mut home_object_proto) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut success = false;
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let mut result = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !StoreToSuper(isolate, home_object_proto, receiver, lookup_key, value, store_origin::kMaybeKeyed)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}
