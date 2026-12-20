// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-classes.cc

use crate::include::v8_maybe::{Nothing_ShouldThrow, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{BitField_ValueKind_0_2, BitField_u32_2_29};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::common::globals::{
    StoreOrigin, allocation_type, kRelaxedStore, kReleaseStore, kStartAtPrototype, kStartAtReceiver,
    new_js_object_type, store_origin,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::execution::arguments::{RuntimeArguments, RuntimeArguments_ChangeValueScope};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AccessorPair, DirectHandle_ClassBoilerplate, DirectHandle_Context, DirectHandle_DescriptorArray,
    DirectHandle_FixedArray, DirectHandle_HeapObject, DirectHandle_JSAny, DirectHandle_JSFunction,
    DirectHandle_JSObject, DirectHandle_JSPrototype, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NameDictionary, DirectHandle_NativeContext, DirectHandle_NumberDictionary, DirectHandle_Object,
    DirectHandle_String_, HandleScope, Handle_Name, Handle_NameDictionary, Handle_NumberDictionary, Handle_Object,
    Handle_String_, direct_handle_AccessorPair_Tagged_AccessorPair_Isolate_ptr_140, direct_handle_JSPrototype,
    direct_handle_Map, direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140,
    direct_handle_String_,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_JSReceiver, MaybeDirectHandle_Object, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::{
    Cast_AccessorPair_Object_Handle, Cast_AccessorPair_Object_Tagged, Cast_DescriptorArray_Object_Handle,
    Cast_JSAny_Object_DirectHandle, Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_Object_Tagged,
    Cast_JSPrototype_Object_Tagged, Cast_JSReceiver_Object_DirectHandle, Cast_NameDictionary_Object_Handle,
    Cast_Name_Object_Handle, Cast_Name_Object_Tagged, Cast_NumberDictionary_Object_Tagged, Cast_Smi_Object_Tagged,
    TryCast_JSPrototype_Object_DirectHandle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{Dictionary_NameDictionary_67b6, Dictionary_NumberDictionary_34b2, NameDictionary};
use crate::src::objects::elements_kind::DICTIONARY_ELEMENTS;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTableBase, HashTable_NameDictionary_bcd9, HashTable_NumberDictionary_b611};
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
use crate::src::objects::oddball_predicates::{IsNull, IsTheHole};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, property_constness, property_kind, property_location};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged_1f9b, Tagged_3308, Tagged_5e7b, Tagged_Context, Tagged_DescriptorArray, Tagged_FixedArrayBase,
    Tagged_MaybeObject, Tagged_Object, Tagged_Smi,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;

pub unsafe fn Runtime_ThrowUnsupportedSuperError(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowUnsupportedSuperError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowUnsupportedSuperError(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError(Isolate::factory(isolate__), message_template::kUnsupportedSuper)
                .op_deref()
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowConstructorNonCallableError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowConstructorNonCallableError(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let constructor = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        SharedFunctionInfo::Name(JSFunction::shared(constructor.op_arrow().op_arrow().op_arrow()).op_arrow()),
        isolate,
    );
    let context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
        Tagged_Context::new_NativeContext(JSFunction::native_context(constructor.op_arrow().op_arrow().op_arrow())),
        isolate,
    );
    let realm_type_error_function = DirectHandle_JSFunction::new_Tagged_JSFunction(
        Cast_JSFunction_Object_Tagged(
            Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), Context::TYPE_ERROR_FUNCTION_INDEX as i32),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if String_::length(name.op_arrow().op_arrow().op_arrow()) == 0 {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError_DirectHandle_JSFunction_MessageTemplate_1052(
                    Isolate::factory(isolate__),
                    realm_type_error_function,
                    message_template::kAnonymousConstructorNonCallable,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let isolate___2 = isolate;
    Isolate::Throw(
        isolate___2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewError_DirectHandle_String__DirectHandle_JSFunction(
                Isolate::factory(isolate___2),
                realm_type_error_function,
                message_template::kConstructorNonCallable,
                name,
            )
            .op_deref()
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowStaticPrototypeError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowStaticPrototypeError(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kStaticPrototype).op_deref().base.base,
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSuperAlreadyCalledError(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSuperAlreadyCalledError(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError(Isolate::factory(isolate__), message_template::kSuperAlreadyCalled)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_ThrowSuperNotCalled(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowSuperNotCalled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowSuperNotCalled(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewReferenceError(Isolate::factory(isolate__), message_template::kSuperNotCalled)
                .op_deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn ThrowNotSuperConstructor(
    isolate: *mut Isolate,
    constructor: DirectHandle_Object,
    function: DirectHandle_JSFunction,
) -> Tagged_Object {
    let mut super_name = DirectHandle_String_::new();
    if IsJSFunction(constructor.op_deref()) {
        super_name = direct_handle_String_(
            SharedFunctionInfo::Name(
                JSFunction::shared(
                    Cast_JSFunction_Object_DirectHandle(constructor, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                )
                .op_arrow(),
            ),
            isolate,
        );
    } else if IsOddball(constructor.op_deref()) {
        super_name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::null_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
    } else {
        super_name = Object::NoSideEffectsToString(isolate, constructor);
    }
    // null constructor
    if String_::length(super_name.op_arrow().op_arrow().op_arrow()) == 0 {
        super_name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::null_string(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
    }
    let function_name = Handle_String_::new_Tagged_String__Isolate_ptr(
        SharedFunctionInfo::Name(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
        isolate,
    );
    // anonymous class
    if String_::length(function_name.op_arrow().op_arrow()) == 0 {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_String_(
                    Isolate::factory(isolate__),
                    message_template::kNotSuperConstructorAnonymousClass,
                    super_name,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let isolate___2 = isolate;
    Isolate::Throw(
        isolate___2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_9a41(
                Isolate::factory(isolate___2),
                message_template::kNotSuperConstructor,
                super_name,
                function_name,
            )
            .op_deref()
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ThrowNotSuperConstructor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ThrowNotSuperConstructor(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let constructor = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 1));
    ThrowNotSuperConstructor(isolate, constructor, function)
}

pub unsafe fn KeyToName_NameDictionary(isolate: *mut Isolate, key: Handle_Object) -> Handle_Name {
    Cast_Name_Object_Handle(key, SourceLocation::CurrentIfDebug())
}

pub unsafe fn KeyToName_NumberDictionary(isolate: *mut Isolate, key: Handle_Object) -> Handle_Name {
    Handle_Name::new_String_(FactoryBase_Factory::NumberToString(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        DirectHandle_Object::new_Object(key),
        number_cache_mode::kBoth,
    ))
}

// Gets |index|'th argument which may be a class constructor object, a class
// prototype object or a class method. In the latter case the following
// post-processing may be required:
// 1) set method's name to a concatenation of |name_prefix| and |key| if the
//    method's shared function info indicates that method does not have a
//    shared name.
pub unsafe fn GetMethodAndSetName_NameDictionary(
    isolate: *mut Isolate,
    args: *mut RuntimeArguments,
    index: Tagged_Smi,
    name_prefix: DirectHandle_String_,
    key: Handle_Object,
) -> MaybeDirectHandle_Object {
    let int_index: i32 = index.value();
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::kFirstDynamicArgumentIndex as i32 {
        return MaybeDirectHandle_Object::new_Object(RuntimeArguments::at_Object(args, int_index));
    }
    let method = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(args, int_index));
    if !SharedFunctionInfo::HasSharedName(JSFunction::shared(method.op_arrow().op_arrow().op_arrow()).op_arrow()) {
        // TODO(ishell): method does not have a shared name at this point only if
        // the key is a computed property name. However, the bytecode generator
        // explicitly generates ToName bytecodes to ensure that the computed
        // property name is properly converted to Name. So, we can actually be smart
        // here and avoid converting Smi keys back to Name.
        let name = DirectHandle_Name::new_Name(KeyToName_NameDictionary(isolate, key));
        if !JSFunction::SetName(isolate, method, name, name_prefix) {
            return MaybeDirectHandle_Object::new();
        }
    }
    MaybeDirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(method)
}

pub unsafe fn GetMethodAndSetName_NumberDictionary(
    isolate: *mut Isolate,
    args: *mut RuntimeArguments,
    index: Tagged_Smi,
    name_prefix: DirectHandle_String_,
    key: Handle_Object,
) -> MaybeDirectHandle_Object {
    let int_index: i32 = index.value();
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::kFirstDynamicArgumentIndex as i32 {
        return MaybeDirectHandle_Object::new_Object(RuntimeArguments::at_Object(args, int_index));
    }
    let method = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(args, int_index));
    if !SharedFunctionInfo::HasSharedName(JSFunction::shared(method.op_arrow().op_arrow().op_arrow()).op_arrow()) {
        // TODO(ishell): method does not have a shared name at this point only if
        // the key is a computed property name. However, the bytecode generator
        // explicitly generates ToName bytecodes to ensure that the computed
        // property name is properly converted to Name. So, we can actually be smart
        // here and avoid converting Smi keys back to Name.
        let name = DirectHandle_Name::new_Name(KeyToName_NumberDictionary(isolate, key));
        if !JSFunction::SetName(isolate, method, name, name_prefix) {
            return MaybeDirectHandle_Object::new();
        }
    }
    MaybeDirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(method)
}

// Gets |index|'th argument which may be a class constructor object, a class
// prototype object or a class method.
// This is a simplified version of GetMethodAndSetName()
// function above that is used when it's guaranteed that the method has
// shared name.
pub unsafe fn GetMethodWithSharedName(
    isolate: *mut Isolate,
    args: *mut RuntimeArguments,
    index: Tagged_Object,
) -> Tagged_Object {
    let int_index = Smi::ToInt(index);
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::kFirstDynamicArgumentIndex as i32 {
        return RuntimeArguments::op_index(args, int_index);
    }
    let method = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(args, int_index));
    Tagged_Object::new_TaggedImpl_1_usize(method.op_deref().base.base)
}

pub unsafe fn ShallowCopyDictionaryTemplate_NameDictionary(
    isolate: *mut Isolate,
    dictionary_template: DirectHandle_NameDictionary,
) -> Handle_NameDictionary {
    let dictionary = Dictionary_NameDictionary_67b6::ShallowCopy(isolate, dictionary_template, allocation_type::kYoung);
    // Clone all AccessorPairs in the dictionary.
    let mut range_1 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let value = Dictionary_NameDictionary_67b6::ValueAt(&raw mut (*dictionary.op_arrow().op_arrow()).base.base, i);
        if IsAccessorPair(value) {
            let mut pair = DirectHandle_AccessorPair::new_Tagged_AccessorPair_Isolate_ptr(
                Cast_AccessorPair_Object_Tagged(value, SourceLocation::CurrentIfDebug()),
                isolate,
            );
            pair = AccessorPair::Copy_(isolate, pair);
            Dictionary_NameDictionary_67b6::ValueAtPut(
                &raw mut (*dictionary.op_arrow().op_arrow()).base.base,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    dictionary
}

pub unsafe fn ShallowCopyDictionaryTemplate_NumberDictionary(
    isolate: *mut Isolate,
    dictionary_template: DirectHandle_NumberDictionary,
) -> Handle_NumberDictionary {
    let dictionary =
        Dictionary_NumberDictionary_34b2::ShallowCopy(isolate, dictionary_template, allocation_type::kYoung);
    // Clone all AccessorPairs in the dictionary.
    let mut range_1 = HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow()).base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let value = Dictionary_NumberDictionary_34b2::ValueAt(
            dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
            i,
        );
        if IsAccessorPair(value) {
            let mut pair = DirectHandle_AccessorPair::new_Tagged_AccessorPair_Isolate_ptr(
                Cast_AccessorPair_Object_Tagged(value, SourceLocation::CurrentIfDebug()),
                isolate,
            );
            pair = AccessorPair::Copy_(isolate, pair);
            Dictionary_NumberDictionary_34b2::ValueAtPut(
                dictionary.op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                i,
                Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base),
                UPDATE_WRITE_BARRIER,
            );
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    dictionary
}

pub unsafe fn SubstituteValues_NameDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle_NameDictionary,
    args: *mut RuntimeArguments,
) -> bool {
    // Replace all indices with proper methods.
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 =
        HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let maybe_key = HashTable_NameDictionary_bcd9::KeyAt(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                i,
            );
            if !HashTable_NameDictionary_bcd9::IsKey(roots, maybe_key) {
                break 'next;
            }
            let key = Handle_Object::new_Tagged_Object_Isolate_ptr(maybe_key, isolate);
            let value = Handle_Object::new_Tagged_Object_Isolate_ptr(
                Dictionary_NameDictionary_67b6::ValueAt(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    i,
                ),
                isolate,
            );
            if IsAccessorPair(value.op_deref()) {
                let pair = Cast_AccessorPair_Object_Handle(value, SourceLocation::CurrentIfDebug());
                let mut tmp = AccessorPair::getter(pair.op_arrow().op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    let mut result = DirectHandle_Object::new();
                    if !GetMethodAndSetName_NameDictionary(
                        isolate,
                        args,
                        Cast_Smi_Object_Tagged(tmp, SourceLocation::CurrentIfDebug()),
                        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::get_string(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        )),
                        key,
                    )
                    .To_Object(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_getter(pair.op_arrow().op_arrow(), result.op_deref(), UPDATE_WRITE_BARRIER);
                }
                tmp = AccessorPair::setter(pair.op_arrow().op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    let mut result = DirectHandle_Object::new();
                    if !GetMethodAndSetName_NameDictionary(
                        isolate,
                        args,
                        Cast_Smi_Object_Tagged(tmp, SourceLocation::CurrentIfDebug()),
                        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::set_string(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        )),
                        key,
                    )
                    .To_Object(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_setter(pair.op_arrow().op_arrow(), result.op_deref(), UPDATE_WRITE_BARRIER);
                }
            } else if IsSmi_Tagged_Object(value.op_deref()) {
                let mut result = DirectHandle_Object::new();
                if !GetMethodAndSetName_NameDictionary(
                    isolate,
                    args,
                    Cast_Smi_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
                    DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase_Factory)),
                    key,
                )
                .To_Object(&raw mut result)
                {
                    return false;
                }
                Dictionary_NameDictionary_67b6::ValueAtPut(
                    &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                    i,
                    result.op_deref(),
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
    dictionary: DirectHandle_NumberDictionary,
    args: *mut RuntimeArguments,
) -> bool {
    // Replace all indices with proper methods.
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 =
        HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let maybe_key = HashTable_NumberDictionary_b611::KeyAt(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                i,
            );
            if !HashTable_NumberDictionary_b611::IsKey(roots, maybe_key) {
                break 'next;
            }
            let key = Handle_Object::new_Tagged_Object_Isolate_ptr(maybe_key, isolate);
            let value = Handle_Object::new_Tagged_Object_Isolate_ptr(
                Dictionary_NumberDictionary_34b2::ValueAt(
                    dictionary.op_arrow().op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    i,
                ),
                isolate,
            );
            if IsAccessorPair(value.op_deref()) {
                let pair = Cast_AccessorPair_Object_Handle(value, SourceLocation::CurrentIfDebug());
                let mut tmp = AccessorPair::getter(pair.op_arrow().op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    let mut result = DirectHandle_Object::new();
                    if !GetMethodAndSetName_NumberDictionary(
                        isolate,
                        args,
                        Cast_Smi_Object_Tagged(tmp, SourceLocation::CurrentIfDebug()),
                        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::get_string(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        )),
                        key,
                    )
                    .To_Object(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_getter(pair.op_arrow().op_arrow(), result.op_deref(), UPDATE_WRITE_BARRIER);
                }
                tmp = AccessorPair::setter(pair.op_arrow().op_arrow());
                if IsSmi_Tagged_Object(tmp) {
                    let mut result = DirectHandle_Object::new();
                    if !GetMethodAndSetName_NumberDictionary(
                        isolate,
                        args,
                        Cast_Smi_Object_Tagged(tmp, SourceLocation::CurrentIfDebug()),
                        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::set_string(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        )),
                        key,
                    )
                    .To_Object(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_setter(pair.op_arrow().op_arrow(), result.op_deref(), UPDATE_WRITE_BARRIER);
                }
            } else if IsSmi_Tagged_Object(value.op_deref()) {
                let mut result = DirectHandle_Object::new();
                if !GetMethodAndSetName_NumberDictionary(
                    isolate,
                    args,
                    Cast_Smi_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
                    DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase_Factory)),
                    key,
                )
                .To_Object(&raw mut result)
                {
                    return false;
                }
                Dictionary_NumberDictionary_34b2::ValueAtPut(
                    dictionary.op_arrow().op_arrow().op_arrow() as *mut Dictionary_NumberDictionary_34b2,
                    i,
                    result.op_deref(),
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
    receiver: DirectHandle_JSObject,
    properties_dictionary: DirectHandle_NameDictionary,
) {
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = HashTableBase::IterateEntries(
        &raw const (*properties_dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base,
    );
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let maybe_key = HashTable_NameDictionary_bcd9::KeyAt(
                &raw mut (*properties_dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                i,
            );
            if !HashTable_NameDictionary_bcd9::IsKey(roots, maybe_key) {
                break 'next;
            }
            let name = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
                Cast_Name_Object_Tagged(maybe_key, SourceLocation::CurrentIfDebug()),
                isolate,
            );
            LookupIterator::UpdateProtector_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(receiver),
                name,
                MaybeDirectHandle_Object::new(),
                MaybeDirectHandle_Object::new(),
            );
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn UpdateProtectors(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSObject,
    properties_template: DirectHandle_DescriptorArray,
) {
    let nof_descriptors =
        DescriptorArray::number_of_descriptors(properties_template.op_arrow().op_arrow().op_arrow()) as i32;
    let mut range_1 = InternalIndex_Range::new(nof_descriptors as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let name = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
            DescriptorArray::GetKey(properties_template.op_arrow().op_arrow().op_arrow(), i),
            isolate,
        );
        LookupIterator::UpdateProtector_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(receiver),
            name,
            MaybeDirectHandle_Object::new(),
            MaybeDirectHandle_Object::new(),
        );
        InternalIndex::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn AddDescriptorsByTemplate(
    isolate: *mut Isolate,
    map: DirectHandle_Map,
    descriptors_template: DirectHandle_DescriptorArray,
    elements_dictionary_template: DirectHandle_NumberDictionary,
    receiver: DirectHandle_JSObject,
    args: *mut RuntimeArguments,
) -> bool {
    let nof_descriptors =
        DescriptorArray::number_of_descriptors(descriptors_template.op_arrow().op_arrow().op_arrow()) as i32;
    let descriptors = DirectHandle_DescriptorArray::new_DescriptorArray(DescriptorArray::Allocate_Isolate(
        isolate,
        nof_descriptors,
        0,
        allocation_type::kYoung,
    ));
    let elements_dictionary: DirectHandle_NumberDictionary = if elements_dictionary_template
        .op_deref()
        .base
        .base
        .op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_slow_element_dictionary().base.base.base)
    {
        elements_dictionary_template
    } else {
        DirectHandle_NumberDictionary::new_NumberDictionary(ShallowCopyDictionaryTemplate_NumberDictionary(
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
        let mut details = DescriptorArray::GetDetails(descriptors_template.op_arrow().op_arrow().op_arrow(), i);
        if details.location() == property_location::kDescriptor && details.kind() == property_kind::kData {
            count = count.wrapping_add(1);
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    let property_array = Factory::NewPropertyArray(Isolate::factory(isolate), count, allocation_type::kYoung);
    // Read values from |descriptors_template| and store possibly post-processed
    // values into "instantiated" |descriptors| array.
    let mut field_index: i32 = 0;
    let in_object_field_count = Map::GetInObjectProperties(map.op_arrow().op_arrow().op_arrow());
    let mut range_2 = InternalIndex_Range::new(nof_descriptors as usize);
    let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
    let end_2 = InternalIndex_Range::end(&raw mut range_2);
    while begin_2.op_ne(end_2) {
        let i = InternalIndex::op_deref(&raw mut begin_2);
        let mut value = DescriptorArray::GetStrongValue(descriptors_template.op_arrow().op_arrow().op_arrow(), i);
        if IsAccessorPair(value) {
            let pair = AccessorPair::Copy_(
                isolate,
                direct_handle_AccessorPair_Tagged_AccessorPair_Isolate_ptr_140(
                    Cast_AccessorPair_Object_Tagged(value, SourceLocation::CurrentIfDebug()),
                    isolate,
                ),
            );
            Tagged_Object::op_assign(&raw mut value, pair.op_deref().base.base);
        }
        let name = DescriptorArray::GetKey(descriptors_template.op_arrow().op_arrow().op_arrow(), i);
        // TODO(v8:5799): consider adding a ClassBoilerplate flag
        // "has_interesting_properties".
        if Name::IsInteresting(name.op_arrow(), isolate) {
            Map::set_may_have_interesting_properties(map.op_arrow().op_arrow().op_arrow(), true);
        }
        let mut details = DescriptorArray::GetDetails(descriptors_template.op_arrow().op_arrow().op_arrow(), i);
        if details.location() == property_location::kDescriptor {
            if details.kind() == property_kind::kData {
                if IsSmi_Tagged_Object(value) {
                    value = GetMethodWithSharedName(isolate, args, value);
                }
                details = details.CopyWithRepresentation(Object::OptimalRepresentation(value));
            } else if IsAccessorPair(value) {
                let pair = Cast_AccessorPair_Object_Tagged(value, SourceLocation::CurrentIfDebug());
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
            let is_inobject: bool = field_index < in_object_field_count;
            let field_offset: i32 = if is_inobject {
                Map::GetInObjectPropertyOffset(map.op_arrow().op_arrow().op_arrow(), field_index)
            } else {
                TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(field_index.wrapping_sub(in_object_field_count))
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
            PropertyArray::set(property_array.op_arrow().op_arrow().op_arrow(), field_index, value);
            field_index = field_index.wrapping_add(1);
            DescriptorArray::Set_Tagged_Name(
                descriptors.op_arrow().op_arrow().op_arrow(),
                i,
                name,
                Tagged_MaybeObject::new_FieldType(FieldType::Any()),
                details,
            );
        } else {
            DescriptorArray::Set_Tagged_Name(
                descriptors.op_arrow().op_arrow().op_arrow(),
                i,
                name,
                Tagged_MaybeObject::new_Object(value),
                details,
            );
        }
        InternalIndex::op_inc(&raw mut begin_2);
    }
    UpdateProtectors(isolate, receiver, descriptors_template);
    Map::InitializeDescriptors(map.op_arrow().op_arrow().op_arrow(), descriptors.op_deref());
    if HashTableBase::NumberOfElements(
        &raw const (*elements_dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
    ) > 0
    {
        if !SubstituteValues_NumberDictionary(isolate, elements_dictionary, args) {
            return false;
        }
        Map::set_elements_kind(map.op_arrow().op_arrow().op_arrow(), DICTIONARY_ELEMENTS);
    }
    if count > 0 {
        Map::SetOutOfObjectUnusedPropertyFields(map.op_arrow().op_arrow().op_arrow(), 0);
    }
    // Atomically commit the changes.
    HeapObject::set_map_Isolate(
        &raw mut (*receiver.op_arrow().op_arrow().op_arrow()).base.base,
        isolate,
        map.op_deref(),
        kReleaseStore,
    );
    if HashTableBase::NumberOfElements(
        &raw const (*elements_dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
    ) > 0
    {
        JSObject::set_elements(
            receiver.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArrayBase::new_NumberDictionary(elements_dictionary.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }
    if *SafeHeapObjectSize::base_value_a903e(&mut PropertyArray::length(
        property_array.op_arrow().op_arrow().op_arrow(),
    )) > 0
    {
        JSReceiver::SetProperties(
            receiver.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
            Tagged_3308::new_PropertyArray(property_array.op_deref()),
        );
    }
    true
}

pub unsafe fn AddDescriptorsByTemplate_NameDictionary(
    isolate: *mut Isolate,
    map: DirectHandle_Map,
    properties_dictionary_template: DirectHandle_NameDictionary,
    elements_dictionary_template: DirectHandle_NumberDictionary,
    computed_properties: DirectHandle_FixedArray,
    receiver: DirectHandle_JSObject,
    args: *mut RuntimeArguments,
) -> bool {
    let computed_properties_length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*computed_properties.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    // Shallow-copy properties template.
    let properties_dictionary = ShallowCopyDictionaryTemplate_NameDictionary(isolate, properties_dictionary_template);
    let elements_dictionary = ShallowCopyDictionaryTemplate_NumberDictionary(isolate, elements_dictionary_template);
    // Merge computed properties with properties and elements dictionary
    // templates.
    for i in 0..computed_properties_length {
        let flags = Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            computed_properties.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        ));
        let value_kind = BitField_ValueKind_0_2::decode(flags as u32);
        let key_index = BitField_u32_2_29::decode(flags as u32) as i32;
        let value = Smi::FromInt(key_index.wrapping_add(1));
        let key = RuntimeArguments::at_Object(args, key_index);
        let mut element: u32 = 0;
        let mut name = Cast_Name_Object_Handle(key, SourceLocation::CurrentIfDebug());
        if Name::AsArrayIndex(name.op_arrow().op_arrow(), &raw mut element) {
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
            if Name::IsInteresting(name.op_arrow().op_arrow(), isolate) {
                // TODO(pthier): Add flags to swiss dictionaries.
                NameDictionary::set_may_have_interesting_properties(properties_dictionary.op_arrow().op_arrow(), true);
            }
        }
    }
    // Replace all indices with proper methods.
    if !SubstituteValues_NameDictionary(
        isolate,
        DirectHandle_NameDictionary::new_NameDictionary(properties_dictionary),
        args,
    ) {
        return false;
    }
    UpdateProtectors_NameDictionary(
        isolate,
        receiver,
        DirectHandle_NameDictionary::new_NameDictionary(properties_dictionary),
    );
    if HashTableBase::NumberOfElements(&raw const (*elements_dictionary.op_arrow().op_arrow()).base.base.base) > 0 {
        if !SubstituteValues_NumberDictionary(
            isolate,
            DirectHandle_NumberDictionary::new_NumberDictionary(elements_dictionary),
            args,
        ) {
            return false;
        }
        Map::set_elements_kind(map.op_arrow().op_arrow().op_arrow(), DICTIONARY_ELEMENTS);
    }
    // Atomically commit the changes.
    HeapObject::set_map_Isolate(
        &raw mut (*receiver.op_arrow().op_arrow().op_arrow()).base.base,
        isolate,
        map.op_deref(),
        kReleaseStore,
    );
    JSReceiver::set_raw_properties_or_hash_RelaxedStoreTag(
        receiver.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
        Tagged_1f9b::new_NameDictionary(properties_dictionary.op_deref()),
        kRelaxedStore,
        UPDATE_WRITE_BARRIER,
    );
    if HashTableBase::NumberOfElements(&raw const (*elements_dictionary.op_arrow().op_arrow()).base.base.base) > 0 {
        JSObject::set_elements(
            receiver.op_arrow().op_arrow().op_arrow(),
            Tagged_FixedArrayBase::new_NumberDictionary(elements_dictionary.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }
    true
}

pub unsafe fn CreateClassPrototype(isolate: *mut Isolate) -> DirectHandle_JSObject {
    // TODO(ishell) Support caching of zero in-object properties map
    // by ObjectLiteralMapFromCache().
    let map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
        Isolate::factory(isolate),
        map,
        allocation_type::kYoung,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ))
}

pub unsafe fn InitClassPrototype(
    isolate: *mut Isolate,
    class_boilerplate: DirectHandle_ClassBoilerplate,
    prototype: DirectHandle_JSObject,
    prototype_parent: DirectHandle_JSPrototype,
    constructor: DirectHandle_JSFunction,
    args: *mut RuntimeArguments,
) -> bool {
    let mut map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*prototype.op_arrow().op_arrow().op_arrow()).base.base),
        isolate,
    );
    map = DirectHandle_Map::new_Map(Map::CopyDropDescriptors(isolate, map));
    Map::set_is_prototype_map(map.op_arrow().op_arrow().op_arrow(), true);
    Map::SetPrototype(isolate, map, prototype_parent, true);
    Isolate::UpdateProtectorsOnSetPrototype(isolate, prototype, DirectHandle_Object::new_JSPrototype(prototype_parent));
    JSFunction::set_prototype_or_initial_map(
        constructor.op_arrow().op_arrow().op_arrow(),
        Tagged_5e7b::new_JSObject(prototype.op_deref()),
        kReleaseStore,
        UPDATE_WRITE_BARRIER,
    );
    Map::SetConstructor(
        map.op_arrow().op_arrow().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(constructor.op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    let computed_properties = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
        ClassBoilerplate::instance_computed_properties(class_boilerplate.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let elements_dictionary_template = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
        Cast_NumberDictionary_Object_Tagged(
            ClassBoilerplate::instance_elements_template(class_boilerplate.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let properties_template = Handle_Object::new_Tagged_Object_Isolate_ptr(
        ClassBoilerplate::instance_properties_template(class_boilerplate.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    if IsDescriptorArray(properties_template.op_deref()) {
        let descriptors_template =
            Cast_DescriptorArray_Object_Handle(properties_template, SourceLocation::CurrentIfDebug());
        // The size of the prototype object is known at this point.
        // So we can create it now and then add the rest instance methods to the
        // map.
        AddDescriptorsByTemplate(
            isolate,
            map,
            DirectHandle_DescriptorArray::new_DescriptorArray(descriptors_template),
            elements_dictionary_template,
            prototype,
            args,
        )
    } else {
        Map::set_is_dictionary_map(map.op_arrow().op_arrow().op_arrow(), true);
        Map::set_is_migration_target(map.op_arrow().op_arrow().op_arrow(), false);
        Map::set_may_have_interesting_properties(map.op_arrow().op_arrow().op_arrow(), true);
        Map::set_construction_counter(map.op_arrow().op_arrow().op_arrow(), Map::kNoSlackTracking);
        let properties_dictionary_template = DirectHandle_NameDictionary::new_NameDictionary(
            Cast_NameDictionary_Object_Handle(properties_template, SourceLocation::CurrentIfDebug()),
        );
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
    class_boilerplate: DirectHandle_ClassBoilerplate,
    constructor_parent: DirectHandle_JSPrototype,
    constructor: DirectHandle_JSFunction,
    args: *mut RuntimeArguments,
) -> bool {
    let mut map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*constructor.op_arrow().op_arrow().op_arrow()).base.base.base.base),
        isolate,
    );
    map = DirectHandle_Map::new_Map(Map::CopyDropDescriptors(isolate, map));
    if !constructor_parent.is_null() {
        // Set map's prototype without enabling prototype setup mode for superclass
        // because it does not make sense.
        Map::SetPrototype(isolate, map, constructor_parent, false);
        // Ensure that setup mode will never be enabled for superclass.
        JSObject::MakePrototypesFast(
            DirectHandle_Object::new_JSPrototype(constructor_parent),
            kStartAtReceiver,
            isolate,
        );
    }
    let elements_dictionary_template = DirectHandle_NumberDictionary::new_Tagged_NumberDictionary(
        Cast_NumberDictionary_Object_Tagged(
            ClassBoilerplate::static_elements_template(class_boilerplate.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let computed_properties = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
        ClassBoilerplate::static_computed_properties(class_boilerplate.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let properties_template = Handle_Object::new_Tagged_Object_Isolate_ptr(
        ClassBoilerplate::static_properties_template(class_boilerplate.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    if IsDescriptorArray(properties_template.op_deref()) {
        let descriptors_template =
            Cast_DescriptorArray_Object_Handle(properties_template, SourceLocation::CurrentIfDebug());
        AddDescriptorsByTemplate(
            isolate,
            map,
            DirectHandle_DescriptorArray::new_DescriptorArray(descriptors_template),
            elements_dictionary_template,
            DirectHandle_JSObject::new_JSFunction_DirectHandle_JSFunction(constructor),
            args,
        )
    } else {
        Map::set_is_dictionary_map(map.op_arrow().op_arrow().op_arrow(), true);
        Map::InitializeDescriptors(
            map.op_arrow().op_arrow().op_arrow(),
            Tagged_DescriptorArray::new_ReadOnly_DescriptorArray(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_descriptor_array(),
            ),
        );
        Map::set_is_migration_target(map.op_arrow().op_arrow().op_arrow(), false);
        Map::set_may_have_interesting_properties(map.op_arrow().op_arrow().op_arrow(), true);
        Map::set_construction_counter(map.op_arrow().op_arrow().op_arrow(), Map::kNoSlackTracking);
        let properties_dictionary_template = DirectHandle_NameDictionary::new_NameDictionary(
            Cast_NameDictionary_Object_Handle(properties_template, SourceLocation::CurrentIfDebug()),
        );
        AddDescriptorsByTemplate_NameDictionary(
            isolate,
            map,
            properties_dictionary_template,
            elements_dictionary_template,
            computed_properties,
            DirectHandle_JSObject::new_JSFunction_DirectHandle_JSFunction(constructor),
            args,
        )
    }
}

pub unsafe fn DefineClass(
    isolate: *mut Isolate,
    class_boilerplate: DirectHandle_ClassBoilerplate,
    super_class: DirectHandle_Object,
    constructor: DirectHandle_JSFunction,
    args: *mut RuntimeArguments,
) -> MaybeDirectHandle_Object {
    let mut prototype_parent = DirectHandle_JSPrototype::new();
    let mut constructor_parent = DirectHandle_JSPrototype::new();
    if IsTheHole(super_class.op_deref()) {
        prototype_parent = DirectHandle_JSPrototype::new_JSObject(Isolate::initial_object_prototype(isolate));
    } else if IsNull(super_class.op_deref()) {
        prototype_parent = DirectHandle_JSPrototype::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    } else if IsConstructor(super_class.op_deref()) {
        let mut maybe_prototype_parent = DirectHandle_Object::new();
        if !Runtime::GetObjectProperty(
            isolate,
            Cast_JSAny_Object_DirectHandle(super_class, SourceLocation::CurrentIfDebug()),
            DirectHandle_Object::new_InternalizedString(FactoryBase_Factory::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            DirectHandle_JSAny::new(),
            std::ptr::null_mut::<bool>(),
        )
        .To_Object(&raw mut maybe_prototype_parent)
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if !TryCast_JSPrototype_Object_DirectHandle(maybe_prototype_parent, &raw mut prototype_parent) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_Object(
                        Isolate::factory(isolate__),
                        message_template::kPrototypeParentNotAnObject,
                        maybe_prototype_parent,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // Create new handle to avoid |constructor_parent| corruption because of
        // |super_class| handle value overwriting via storing to
        // args[ClassBoilerplate::kPrototypeArgumentIndex] below.
        constructor_parent = direct_handle_JSPrototype(
            Cast_JSPrototype_Object_Tagged(super_class.op_deref(), SourceLocation::CurrentIfDebug()),
            isolate,
        );
    } else {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate___2),
                    message_template::kExtendsValueNotConstructor,
                    super_class,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let prototype = CreateClassPrototype(isolate);
    // Temporarily change ClassBoilerplate::kPrototypeArgumentIndex for the
    // subsequent calls, but use a scope to make sure to change it back before
    // returning, to not corrupt the caller's argument frame (in particular, for
    // the interpreter, to not clobber the register frame).
    let _set_prototype_value_scope = rt::scoped(RuntimeArguments_ChangeValueScope::new(
        isolate,
        args,
        ClassBoilerplate::kPrototypeArgumentIndex as i32,
        Tagged_Object::new_TaggedImpl_1_usize(prototype.op_deref().base.base),
    ));
    if !InitClassConstructor(isolate, class_boilerplate, constructor_parent, constructor, args)
        || !InitClassPrototype(isolate, class_boilerplate, prototype, prototype_parent, constructor, args)
    {
        return MaybeDirectHandle_Object::new();
    }
    if (*v8_flags.p()).log_maps.to_bool() {
        let empty_map = DirectHandle_Map::new();
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapEvent(
                Isolate::v8_file_logger(isolate),
                c"InitialMap".as_ptr(),
                empty_map,
                direct_handle_Map(
                    HeapObject::map(&raw const (*constructor.op_arrow().op_arrow().op_arrow()).base.base.base.base),
                    isolate,
                ),
                c"init class constructor".as_ptr(),
                DirectHandle_HeapObject::new_String_(SharedFunctionInfo::DebugName(
                    isolate,
                    direct_handle_SharedFunctionInfo_Tagged_SharedFunctionInfo_Isolate_ptr_140(
                        JSFunction::shared(constructor.op_arrow().op_arrow().op_arrow()),
                        isolate,
                    ),
                    AllowAllocation::new(true),
                )),
            );
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::MapEvent(
                Isolate::v8_file_logger(isolate),
                c"InitialMap".as_ptr(),
                empty_map,
                direct_handle_Map(
                    HeapObject::map(&raw const (*prototype.op_arrow().op_arrow().op_arrow()).base.base),
                    isolate,
                ),
                c"init class prototype".as_ptr(),
                DirectHandle_HeapObject::new(),
            );
        }
    }
    MaybeDirectHandle_Object::new_JSObject_DirectHandle_JSObject(prototype)
}

pub unsafe fn Runtime_DefineClass(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineClass(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineClass(mut args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let class_boilerplate =
        DirectHandle_ClassBoilerplate::new_ClassBoilerplate(RuntimeArguments::at_ClassBoilerplate(&raw const args, 0));
    let constructor = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 1));
    let super_class = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !DefineClass(isolate, class_boilerplate, super_class, constructor, &raw mut args).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub type SuperMode = i32;
pub mod super_mode {
    pub const kLoad: i32 = 0;
    pub const kStore: i32 = 1;
}

pub unsafe fn GetSuperHolder(
    isolate: *mut Isolate,
    home_object_proto: DirectHandle_Object,
    mode: SuperMode,
    key: *mut PropertyKey,
) -> MaybeDirectHandle_JSReceiver {
    if !IsJSReceiver(home_object_proto.op_deref()) {
        let message: MessageTemplate = if mode == super_mode::kLoad {
            message_template::kNonObjectPropertyLoadWithProperty
        } else {
            message_template::kNonObjectPropertyStoreWithProperty
        };
        let name = PropertyKey::GetName(key, isolate);
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_a673(Isolate::factory(isolate__), message, home_object_proto, name)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(Cast_JSReceiver_Object_DirectHandle(
        home_object_proto,
        SourceLocation::CurrentIfDebug(),
    ))
}

pub unsafe fn LoadFromSuper(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSAny,
    home_object_proto: DirectHandle_Object,
    key: *mut PropertyKey,
) -> MaybeDirectHandle_Object {
    let mut holder = DirectHandle_JSReceiver::new();
    if !GetSuperHolder(isolate, home_object_proto, super_mode::kLoad, key).To_JSReceiver(&raw mut holder) {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        &raw mut it,
        isolate,
        receiver,
        *key,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(holder),
        LookupIterator::DEFAULT,
    );
    let mut result = DirectHandle_Object::new();
    if !Object::GetProperty(&raw mut it, false).To_Object_DirectHandle_Object_ptr(&raw mut result) {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result)
}

pub unsafe fn GetHomeObjectPrototype(
    isolate: *mut Isolate,
    home_object: DirectHandle_JSObject,
) -> MaybeDirectHandle_Object {
    if IsAccessCheckNeeded_Tagged_HeapObject(home_object.op_deref().base)
        && !Isolate::MayAccess(
            isolate,
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context(isolate)),
            home_object,
        )
    {
        if Isolate::ReportFailedAccessCheck(isolate, home_object).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    let mut iter = rt::room!(PrototypeIterator);
    PrototypeIterator::ctor_DirectHandle_JSReceiver(
        &raw mut iter,
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(home_object),
        kStartAtPrototype,
        PrototypeIterator::END_AT_NULL,
    );
    MaybeDirectHandle_Object::new_JSPrototype(PrototypeIterator::GetCurrent_JSPrototype_PrototypeIterator_ref(
        &raw const iter,
    ))
}

pub unsafe fn Runtime_LoadFromSuper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadFromSuper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadFromSuper(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let home_object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 1));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 2));
    let mut home_object_proto = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !GetHomeObjectPrototype(isolate, home_object).To_Object(&raw mut home_object_proto) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut key = rt::room!(PropertyKey);
    PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
    let mut result__ = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !LoadFromSuper(isolate, receiver, home_object_proto, &raw mut key).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_LoadKeyedFromSuper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadKeyedFromSuper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadKeyedFromSuper(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let home_object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 1));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut home_object_proto = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !GetHomeObjectPrototype(isolate, home_object).To_Object(&raw mut home_object_proto) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut success = false;
    let mut lookup_key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !LoadFromSuper(isolate, receiver, home_object_proto, &raw mut lookup_key).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn StoreToSuper(
    isolate: *mut Isolate,
    home_object_proto: DirectHandle_Object,
    receiver: DirectHandle_JSAny,
    key: *mut PropertyKey,
    value: DirectHandle_Object,
    store_origin: StoreOrigin,
) -> MaybeDirectHandle_Object {
    let mut holder = DirectHandle_JSReceiver::new();
    if !GetSuperHolder(isolate, home_object_proto, super_mode::kStore, key).To_JSReceiver(&raw mut holder) {
        return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
    }
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        &raw mut it,
        isolate,
        receiver,
        *key,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(holder),
        LookupIterator::DEFAULT,
    );
    if Object::SetSuperProperty(&raw mut it, value, store_origin, Nothing_ShouldThrow()).IsEmpty() {
        return MaybeDirectHandle_Object::new();
    }
    MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
}

pub unsafe fn Runtime_StoreToSuper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreToSuper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreToSuper(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let home_object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 1));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 2));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 3));
    let mut home_object_proto = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !GetHomeObjectPrototype(isolate, home_object).To_Object(&raw mut home_object_proto) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut key = rt::room!(PropertyKey);
    PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
    let mut result__ = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !StoreToSuper(isolate, home_object_proto, receiver, &raw mut key, value, store_origin::kNamed)
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_StoreKeyedToSuper(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StoreKeyedToSuper(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StoreKeyedToSuper(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let home_object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 1));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 3));
    let mut home_object_proto = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !GetHomeObjectPrototype(isolate, home_object).To_Object(&raw mut home_object_proto) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut success = false;
    let mut lookup_key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let mut result__ = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !StoreToSuper(isolate, home_object_proto, receiver, &raw mut lookup_key, value, store_origin::kMaybeKeyed)
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    result__.op_deref()
}
