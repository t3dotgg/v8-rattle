// Copyright 2014 the V8 project authors. All rights reserved.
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
// From test/common/types-fuzz.h

use crate::instance_types;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::OptionalPersistentHandlesScope;
use crate::lib::utility::swap_mut;
use crate::lib::vector::{VectorObjectHandle, vector};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::compiler::js_heap_broker::{
    CanonicalPersistentHandle, CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::{PersistentHandles, PersistentHandlesScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::is_heap_number;
use crate::src::objects::hole::{Hole, TheHole, UninitializedHole};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Oddball, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types {
    pub none: Type,
    pub negative31: Type,
    pub null: Type,
    pub undefined: Type,
    pub boolean: Type,
    pub unsigned30: Type,
    pub minus_zero: Type,
    pub nan: Type,
    pub symbol: Type,
    pub internalized_string: Type,
    pub other_callable: Type,
    pub other_object: Type,
    pub other_undetectable: Type,
    pub callable_proxy: Type,
    pub other_proxy: Type,
    pub callable_function: Type,
    pub class_constructor: Type,
    pub bound_function: Type,
    pub other_internal: Type,
    pub external_pointer: Type,
    pub array: Type,
    pub unsigned_bigint63: Type,
    pub other_unsigned_bigint64: Type,
    pub negative_bigint63: Type,
    pub other_bigint: Type,
    pub wasm_object: Type,
    pub sandboxed_pointer: Type,
    pub machine: Type,
    pub hole: Type,
    pub string_wrapper: Type,
    pub typed_array: Type,
    pub signed31: Type,
    pub signed32: Type,
    pub signed32_or_minus_zero: Type,
    pub signed32_or_minus_zero_or_nan: Type,
    pub negative32: Type,
    pub unsigned31: Type,
    pub unsigned32: Type,
    pub unsigned32_or_minus_zero: Type,
    pub unsigned32_or_minus_zero_or_nan: Type,
    pub integral32: Type,
    pub integral32_or_minus_zero: Type,
    pub integral32_or_minus_zero_or_nan: Type,
    pub plain_number: Type,
    pub ordered_number: Type,
    pub minus_zero_or_nan: Type,
    pub number: Type,
    pub signed_bigint64: Type,
    pub unsigned_bigint64: Type,
    pub bigint: Type,
    pub numeric: Type,
    pub string: Type,
    pub string_or_string_wrapper: Type,
    pub unique_name: Type,
    pub name: Type,
    pub internalized_string_or_null: Type,
    pub boolean_or_number: Type,
    pub boolean_or_null_or_number: Type,
    pub boolean_or_null_or_undefined: Type,
    pub null_or_number: Type,
    pub null_or_undefined: Type,
    pub undetectable: Type,
    pub number_or_hole: Type,
    pub number_or_oddball: Type,
    pub number_or_oddball_or_hole: Type,
    pub numeric_or_string: Type,
    pub number_or_undefined: Type,
    pub number_or_undefined_or_hole: Type,
    pub plain_primitive: Type,
    pub non_bigint_primitive: Type,
    pub primitive: Type,
    pub other_undetectable_or_undefined: Type,
    pub proxy: Type,
    pub array_or_other_object: Type,
    pub array_or_proxy: Type,
    pub string_wrapper_or_other_object: Type,
    pub function: Type,
    pub detectable_callable: Type,
    pub callable: Type,
    pub non_callable: Type,
    pub non_callable_or_null: Type,
    pub detectable_object: Type,
    pub detectable_receiver: Type,
    pub detectable_receiver_or_null: Type,
    pub object: Type,
    pub receiver: Type,
    pub receiver_or_undefined: Type,
    pub receiver_or_null: Type,
    pub receiver_or_null_or_undefined: Type,
    pub symbol_or_receiver: Type,
    pub string_or_receiver: Type,
    pub unique: Type,
    pub internal: Type,
    pub non_internal: Type,
    pub non_bigint: Type,
    pub non_number: Type,
    pub string_or_oddball: Type,
    pub any: Type,
    pub signed_small: Type,
    pub unsigned_small: Type,
    pub smi_constant: Type,
    pub signed32_constant: Type,
    pub object_constant1: Type,
    pub object_constant2: Type,
    pub array_constant: Type,
    pub uninitialized_constant: Type,
    pub integer: Type,
    pub types: vector<Type, allocator<Type>>,
    pub values: VectorObjectHandle,
    /// "Integer" values used for range limits.
    pub integers: DirectHandleVector<Object>,
    pub zone: *mut Zone,
    pub js_heap_broker: JSHeapBroker,
    pub js_heap_broker_scope: JSHeapBrokerScopeForTesting,
    pub persistent_scope: OptionalPersistentHandlesScope,
    pub current_broker: CurrentHeapBrokerScope,
    pub rng: *mut RandomNumberGenerator,
}

impl Types {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        mut isolate: *mut Isolate,
        rng: *mut RandomNumberGenerator,
    ) {
        (*this).none = Type::new();
        (*this).negative31 = Type::new();
        (*this).null = Type::new();
        (*this).undefined = Type::new();
        (*this).boolean = Type::new();
        (*this).unsigned30 = Type::new();
        (*this).minus_zero = Type::new();
        (*this).nan = Type::new();
        (*this).symbol = Type::new();
        (*this).internalized_string = Type::new();
        (*this).other_callable = Type::new();
        (*this).other_object = Type::new();
        (*this).other_undetectable = Type::new();
        (*this).callable_proxy = Type::new();
        (*this).other_proxy = Type::new();
        (*this).callable_function = Type::new();
        (*this).class_constructor = Type::new();
        (*this).bound_function = Type::new();
        (*this).other_internal = Type::new();
        (*this).external_pointer = Type::new();
        (*this).array = Type::new();
        (*this).unsigned_bigint63 = Type::new();
        (*this).other_unsigned_bigint64 = Type::new();
        (*this).negative_bigint63 = Type::new();
        (*this).other_bigint = Type::new();
        (*this).wasm_object = Type::new();
        (*this).sandboxed_pointer = Type::new();
        (*this).machine = Type::new();
        (*this).hole = Type::new();
        (*this).string_wrapper = Type::new();
        (*this).typed_array = Type::new();
        (*this).signed31 = Type::new();
        (*this).signed32 = Type::new();
        (*this).signed32_or_minus_zero = Type::new();
        (*this).signed32_or_minus_zero_or_nan = Type::new();
        (*this).negative32 = Type::new();
        (*this).unsigned31 = Type::new();
        (*this).unsigned32 = Type::new();
        (*this).unsigned32_or_minus_zero = Type::new();
        (*this).unsigned32_or_minus_zero_or_nan = Type::new();
        (*this).integral32 = Type::new();
        (*this).integral32_or_minus_zero = Type::new();
        (*this).integral32_or_minus_zero_or_nan = Type::new();
        (*this).plain_number = Type::new();
        (*this).ordered_number = Type::new();
        (*this).minus_zero_or_nan = Type::new();
        (*this).number = Type::new();
        (*this).signed_bigint64 = Type::new();
        (*this).unsigned_bigint64 = Type::new();
        (*this).bigint = Type::new();
        (*this).numeric = Type::new();
        (*this).string = Type::new();
        (*this).string_or_string_wrapper = Type::new();
        (*this).unique_name = Type::new();
        (*this).name = Type::new();
        (*this).internalized_string_or_null = Type::new();
        (*this).boolean_or_number = Type::new();
        (*this).boolean_or_null_or_number = Type::new();
        (*this).boolean_or_null_or_undefined = Type::new();
        (*this).null_or_number = Type::new();
        (*this).null_or_undefined = Type::new();
        (*this).undetectable = Type::new();
        (*this).number_or_hole = Type::new();
        (*this).number_or_oddball = Type::new();
        (*this).number_or_oddball_or_hole = Type::new();
        (*this).numeric_or_string = Type::new();
        (*this).number_or_undefined = Type::new();
        (*this).number_or_undefined_or_hole = Type::new();
        (*this).plain_primitive = Type::new();
        (*this).non_bigint_primitive = Type::new();
        (*this).primitive = Type::new();
        (*this).other_undetectable_or_undefined = Type::new();
        (*this).proxy = Type::new();
        (*this).array_or_other_object = Type::new();
        (*this).array_or_proxy = Type::new();
        (*this).string_wrapper_or_other_object = Type::new();
        (*this).function = Type::new();
        (*this).detectable_callable = Type::new();
        (*this).callable = Type::new();
        (*this).non_callable = Type::new();
        (*this).non_callable_or_null = Type::new();
        (*this).detectable_object = Type::new();
        (*this).detectable_receiver = Type::new();
        (*this).detectable_receiver_or_null = Type::new();
        (*this).object = Type::new();
        (*this).receiver = Type::new();
        (*this).receiver_or_undefined = Type::new();
        (*this).receiver_or_null = Type::new();
        (*this).receiver_or_null_or_undefined = Type::new();
        (*this).symbol_or_receiver = Type::new();
        (*this).string_or_receiver = Type::new();
        (*this).unique = Type::new();
        (*this).internal = Type::new();
        (*this).non_internal = Type::new();
        (*this).non_bigint = Type::new();
        (*this).non_number = Type::new();
        (*this).string_or_oddball = Type::new();
        (*this).any = Type::new();
        (*this).signed_small = Type::new();
        (*this).unsigned_small = Type::new();
        (*this).smi_constant = Type::new();
        (*this).signed32_constant = Type::new();
        (*this).object_constant1 = Type::new();
        (*this).object_constant2 = Type::new();
        (*this).array_constant = Type::new();
        (*this).uninitialized_constant = Type::new();
        (*this).integer = Type::new();
        (*this).types = vector::<Type, allocator<Type>>::new();
        (*this).values = VectorObjectHandle::new();
        (*this).integers = DirectHandleVector::<Object>::new(isolate);
        (*this).zone = zone;
        JSHeapBroker::construct(&raw mut (*this).js_heap_broker, isolate, zone);
        (*this).js_heap_broker_scope =
            JSHeapBrokerScopeForTesting::with_isolate(&raw mut (*this).js_heap_broker, isolate, zone);
        (*this).persistent_scope = OptionalPersistentHandlesScope::new();
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).js_heap_broker);
        (*this).rng = rng;
        (*this).none = Type::none();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).none);
        (*this).negative31 = Type::negative31();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).negative31);
        (*this).null = Type::null();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).null);
        (*this).undefined = Type::undefined();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).undefined);
        (*this).boolean = Type::boolean();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).boolean);
        (*this).unsigned30 = Type::unsigned30();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).unsigned30);
        (*this).minus_zero = Type::minus_zero();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).minus_zero);
        (*this).nan = Type::nan();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).nan);
        (*this).symbol = Type::symbol();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).symbol);
        (*this).internalized_string = Type::internalized_string();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).internalized_string);
        (*this).other_callable = Type::other_callable();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).other_callable);
        (*this).other_object = Type::other_object();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).other_object);
        (*this).other_undetectable = Type::other_undetectable();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).other_undetectable);
        (*this).callable_proxy = Type::callable_proxy();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).callable_proxy);
        (*this).other_proxy = Type::other_proxy();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).other_proxy);
        (*this).callable_function = Type::callable_function();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).callable_function);
        (*this).class_constructor = Type::class_constructor();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).class_constructor);
        (*this).bound_function = Type::bound_function();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).bound_function);
        (*this).other_internal = Type::other_internal();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).other_internal);
        (*this).external_pointer = Type::external_pointer();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).external_pointer);
        (*this).array = Type::array();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).array);
        (*this).unsigned_bigint63 = Type::unsigned_bigint63();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).unsigned_bigint63);
        (*this).other_unsigned_bigint64 = Type::other_unsigned_bigint64();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).other_unsigned_bigint64);
        (*this).negative_bigint63 = Type::negative_bigint63();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).negative_bigint63);
        (*this).other_bigint = Type::other_bigint();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).other_bigint);
        (*this).wasm_object = Type::wasm_object();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).wasm_object);
        (*this).sandboxed_pointer = Type::sandboxed_pointer();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).sandboxed_pointer);
        (*this).machine = Type::machine();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).machine);
        (*this).hole = Type::hole();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).hole);
        (*this).string_wrapper = Type::string_wrapper();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).string_wrapper);
        (*this).typed_array = Type::typed_array();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).typed_array);
        (*this).signed31 = Type::signed31();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).signed31);
        (*this).signed32 = Type::signed32();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).signed32);
        (*this).signed32_or_minus_zero = Type::signed32_or_minus_zero();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).signed32_or_minus_zero);
        (*this).signed32_or_minus_zero_or_nan = Type::signed32_or_minus_zero_or_nan();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).signed32_or_minus_zero_or_nan);
        (*this).negative32 = Type::negative32();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).negative32);
        (*this).unsigned31 = Type::unsigned31();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).unsigned31);
        (*this).unsigned32 = Type::unsigned32();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).unsigned32);
        (*this).unsigned32_or_minus_zero = Type::unsigned32_or_minus_zero();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).unsigned32_or_minus_zero);
        (*this).unsigned32_or_minus_zero_or_nan = Type::unsigned32_or_minus_zero_or_nan();
        vector::<Type, allocator<Type>>::push_back_copy(
            &raw mut (*this).types,
            (*this).unsigned32_or_minus_zero_or_nan,
        );
        (*this).integral32 = Type::integral32();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).integral32);
        (*this).integral32_or_minus_zero = Type::integral32_or_minus_zero();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).integral32_or_minus_zero);
        (*this).integral32_or_minus_zero_or_nan = Type::integral32_or_minus_zero_or_nan();
        vector::<Type, allocator<Type>>::push_back_copy(
            &raw mut (*this).types,
            (*this).integral32_or_minus_zero_or_nan,
        );
        (*this).plain_number = Type::plain_number();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).plain_number);
        (*this).ordered_number = Type::ordered_number();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).ordered_number);
        (*this).minus_zero_or_nan = Type::minus_zero_or_nan();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).minus_zero_or_nan);
        (*this).number = Type::number();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).number);
        (*this).signed_bigint64 = Type::signed_bigint64();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).signed_bigint64);
        (*this).unsigned_bigint64 = Type::unsigned_bigint64();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).unsigned_bigint64);
        (*this).bigint = Type::bigint();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).bigint);
        (*this).numeric = Type::numeric();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).numeric);
        (*this).string = Type::string();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).string);
        (*this).string_or_string_wrapper = Type::string_or_string_wrapper();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).string_or_string_wrapper);
        (*this).unique_name = Type::unique_name();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).unique_name);
        (*this).name = Type::name();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).name);
        (*this).internalized_string_or_null = Type::internalized_string_or_null();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).internalized_string_or_null);
        (*this).boolean_or_number = Type::boolean_or_number();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).boolean_or_number);
        (*this).boolean_or_null_or_number = Type::boolean_or_null_or_number();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).boolean_or_null_or_number);
        (*this).boolean_or_null_or_undefined = Type::boolean_or_null_or_undefined();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).boolean_or_null_or_undefined);
        (*this).null_or_number = Type::null_or_number();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).null_or_number);
        (*this).null_or_undefined = Type::null_or_undefined();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).null_or_undefined);
        (*this).undetectable = Type::undetectable();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).undetectable);
        (*this).number_or_hole = Type::number_or_hole();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).number_or_hole);
        (*this).number_or_oddball = Type::number_or_oddball();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).number_or_oddball);
        (*this).number_or_oddball_or_hole = Type::number_or_oddball_or_hole();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).number_or_oddball_or_hole);
        (*this).numeric_or_string = Type::numeric_or_string();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).numeric_or_string);
        (*this).number_or_undefined = Type::number_or_undefined();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).number_or_undefined);
        (*this).number_or_undefined_or_hole = Type::number_or_undefined_or_hole();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).number_or_undefined_or_hole);
        (*this).plain_primitive = Type::plain_primitive();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).plain_primitive);
        (*this).non_bigint_primitive = Type::non_bigint_primitive();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).non_bigint_primitive);
        (*this).primitive = Type::primitive();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).primitive);
        (*this).other_undetectable_or_undefined = Type::other_undetectable_or_undefined();
        vector::<Type, allocator<Type>>::push_back_copy(
            &raw mut (*this).types,
            (*this).other_undetectable_or_undefined,
        );
        (*this).proxy = Type::proxy();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).proxy);
        (*this).array_or_other_object = Type::array_or_other_object();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).array_or_other_object);
        (*this).array_or_proxy = Type::array_or_proxy();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).array_or_proxy);
        (*this).string_wrapper_or_other_object = Type::string_wrapper_or_other_object();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).string_wrapper_or_other_object);
        (*this).function = Type::function();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).function);
        (*this).detectable_callable = Type::detectable_callable();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).detectable_callable);
        (*this).callable = Type::callable();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).callable);
        (*this).non_callable = Type::non_callable();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).non_callable);
        (*this).non_callable_or_null = Type::non_callable_or_null();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).non_callable_or_null);
        (*this).detectable_object = Type::detectable_object();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).detectable_object);
        (*this).detectable_receiver = Type::detectable_receiver();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).detectable_receiver);
        (*this).detectable_receiver_or_null = Type::detectable_receiver_or_null();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).detectable_receiver_or_null);
        (*this).object = Type::object();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).object);
        (*this).receiver = Type::receiver();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).receiver);
        (*this).receiver_or_undefined = Type::receiver_or_undefined();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).receiver_or_undefined);
        (*this).receiver_or_null = Type::receiver_or_null();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).receiver_or_null);
        (*this).receiver_or_null_or_undefined = Type::receiver_or_null_or_undefined();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).receiver_or_null_or_undefined);
        (*this).symbol_or_receiver = Type::symbol_or_receiver();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).symbol_or_receiver);
        (*this).string_or_receiver = Type::string_or_receiver();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).string_or_receiver);
        (*this).unique = Type::unique();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).unique);
        (*this).internal = Type::internal();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).internal);
        (*this).non_internal = Type::non_internal();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).non_internal);
        (*this).non_bigint = Type::non_bigint();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).non_bigint);
        (*this).non_number = Type::non_number();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).non_number);
        (*this).string_or_oddball = Type::string_or_oddball();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).string_or_oddball);
        (*this).any = Type::any();
        vector::<Type, allocator<Type>>::push_back_copy(&raw mut (*this).types, (*this).any);
        if !PersistentHandlesScope::is_active(isolate) {
            OptionalPersistentHandlesScope::emplace_3::<Isolate>(&raw mut (*this).persistent_scope, &raw mut isolate);
        }
        (*this).signed_small = Type::signed_small();
        (*this).unsigned_small = Type::unsigned_small();
        let object_map = DirectHandle::<Map>::from_handle(Self::canonical_handle_handle::<Map>(
            this,
            Factory::new_contextful_map_for_current_context(
                Isolate::factory(isolate),
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ),
        ));
        let smi = Self::canonical_handle::<TaggedSmi, Smi>(this, Smi::from_int(666));
        let boxed_smi = Self::canonical_handle_handle::<HeapNumber>(
            this,
            FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                666.0,
            ),
        );
        let signed32 = Self::canonical_handle_handle::<HeapNumber>(
            this,
            FactoryBase::<Factory>::new_heap_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1073741824.0,
            ),
        );
        let float1 = Self::canonical_handle_handle::<HeapNumber>(
            this,
            FactoryBase::<Factory>::new_heap_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 1.53),
        );
        let float2 = Self::canonical_handle_handle::<HeapNumber>(
            this,
            FactoryBase::<Factory>::new_heap_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.53),
        );
        // float3 is identical to float1 in order to test that other_number_constant
        // types are equal by double value and not by handle pointer value.
        let float3 = Self::canonical_handle_handle::<HeapNumber>(
            this,
            FactoryBase::<Factory>::new_heap_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 1.53),
        );
        let object1 = Self::canonical_handle_handle::<JSObject>(
            this,
            Factory::new_js_object_from_map(
                Isolate::factory(isolate),
                object_map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        );
        let object2 = Self::canonical_handle_handle::<JSObject>(
            this,
            Factory::new_js_object_from_map(
                Isolate::factory(isolate),
                object_map,
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        );
        let array = Self::canonical_handle_handle::<JSArray>(
            this,
            Factory::new_js_array(
                Isolate::factory(isolate),
                20,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            ),
        );
        let uninitialized = Handle::<Hole>::from_handle::<UninitializedHole>(
            FactoryBase::<Factory>::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        let undefined = Handle::<Oddball>::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        let nan = FactoryBase::<Factory>::nan_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
        let the_hole_value = Handle::<Hole>::from_handle::<TheHole>(FactoryBase::<Factory>::the_hole_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        (*this).smi_constant =
            Type::constant_js_heap_broker(Self::js_heap_broker(this), Handle::<Object>::from_handle::<Smi>(smi), zone);
        (*this).signed32_constant = Type::constant(HeapNumber::value(signed32.arrow().arrow()), zone);
        (*this).object_constant1 = Type::constant_js_heap_broker(
            Self::js_heap_broker(this),
            Handle::<Object>::from_handle::<JSObject>(object1),
            zone,
        );
        (*this).object_constant2 = Type::constant_js_heap_broker(
            Self::js_heap_broker(this),
            Handle::<Object>::from_handle::<JSObject>(object2),
            zone,
        );
        (*this).array_constant = Type::constant_js_heap_broker(
            Self::js_heap_broker(this),
            Handle::<Object>::from_handle::<JSArray>(array),
            zone,
        );
        (*this).uninitialized_constant = Type::constant_js_heap_broker(
            Self::js_heap_broker(this),
            Handle::<Object>::from_handle::<Hole>(uninitialized),
            zone,
        );
        VectorObjectHandle::push_back_move(&raw mut (*this).values, Handle::<Object>::from_handle::<Smi>(smi));
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<HeapNumber>(boxed_smi),
        );
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<HeapNumber>(signed32),
        );
        VectorObjectHandle::push_back_move(&raw mut (*this).values, Handle::<Object>::from_handle::<JSObject>(object1));
        VectorObjectHandle::push_back_move(&raw mut (*this).values, Handle::<Object>::from_handle::<JSObject>(object2));
        VectorObjectHandle::push_back_move(&raw mut (*this).values, Handle::<Object>::from_handle::<JSArray>(array));
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<Hole>(uninitialized),
        );
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<Oddball>(undefined),
        );
        VectorObjectHandle::push_back_move(&raw mut (*this).values, Handle::<Object>::from_handle::<HeapNumber>(nan));
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<Hole>(the_hole_value),
        );
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<HeapNumber>(float1),
        );
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<HeapNumber>(float2),
        );
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<HeapNumber>(float3),
        );
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<InternalizedString>(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        );
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<String>(Self::canonical_handle_handle::<String>(
                this,
                Factory::new_string_from_static_chars::<46>(
                    Isolate::factory(isolate),
                    rt::literal(b"I'm a little string value, short and stout...\0"),
                    AllocationType::Young,
                ),
            )),
        );
        VectorObjectHandle::push_back_move(
            &raw mut (*this).values,
            Handle::<Object>::from_handle::<String>(Self::canonical_handle_handle::<String>(
                this,
                Factory::new_string_from_static_chars::<53>(
                    Isolate::factory(isolate),
                    rt::literal(b"Ask not for whom the typer types; it types for thee.\0"),
                    AllocationType::Young,
                ),
            )),
        );
        for obj in rt::values(
            VectorObjectHandle::begin_mut(&raw mut (*this).values).__i,
            VectorObjectHandle::end_mut(&raw mut (*this).values).__i,
        ) {
            vector::<Type, allocator<Type>>::push_back_move(
                &raw mut (*this).types,
                Type::constant_js_heap_broker(Self::js_heap_broker(this), obj, zone),
            );
        }
        DirectHandleVector::<Object>::push_back(
            &raw mut (*this).integers,
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                -f64::INFINITY,
            )),
        );
        DirectHandleVector::<Object>::push_back(
            &raw mut (*this).integers,
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                f64::INFINITY,
            )),
        );
        DirectHandleVector::<Object>::push_back(
            &raw mut (*this).integers,
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                RandomNumberGenerator::next_int_with_max((*this).rng, 10).wrapping_neg() as f64,
            )),
        );
        DirectHandleVector::<Object>::push_back(
            &raw mut (*this).integers,
            DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                RandomNumberGenerator::next_int_with_max((*this).rng, 10) as f64,
            )),
        );
        for _ in 0..10i32 {
            let mut x = RandomNumberGenerator::next_int((*this).rng) as f64;
            DirectHandleVector::<Object>::push_back(
                &raw mut (*this).integers,
                DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    x,
                )),
            );
            x *= RandomNumberGenerator::next_int((*this).rng) as f64;
            if !is_minus_zero(x) {
                DirectHandleVector::<Object>::push_back(
                    &raw mut (*this).integers,
                    DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_young(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        x,
                    )),
                );
            }
        }
        (*this).integer = Type::range_f64(-f64::INFINITY, f64::INFINITY, zone);
        for _ in 0..30i32 {
            vector::<Type, allocator<Type>>::push_back_move(&raw mut (*this).types, Self::fuzz(this, 4));
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if OptionalPersistentHandlesScope::to_bool(&raw const (*this).persistent_scope) {
            &mut rt::scoped(PersistentHandlesScope::detach(OptionalPersistentHandlesScope::arrow_mut_2(
                &raw mut (*this).persistent_scope,
            )))
            .0 as *mut unique_ptr<PersistentHandles, default_delete<PersistentHandles>>;
        }
        OptionalPersistentHandlesScope::destroy(&raw mut (*this).persistent_scope);
        JSHeapBrokerScopeForTesting::destroy(&raw mut (*this).js_heap_broker_scope);
        JSHeapBroker::destroy(&raw mut (*this).js_heap_broker);
        DirectHandleVector::<Object>::destroy(&raw mut (*this).integers);
        VectorObjectHandle::destroy(&raw mut (*this).values);
        vector::<Type, allocator<Type>>::destroy(&raw mut (*this).types);
    }

    #[inline]
    pub unsafe fn constant(this: *mut Self, value: f64) -> Type { Type::constant(value, (*this).zone) }

    #[inline]
    pub unsafe fn constant_object(this: *mut Self, value: Handle<Object>) -> Type {
        Type::constant_js_heap_broker(Self::js_heap_broker(this), value, (*this).zone)
    }

    #[inline]
    pub unsafe fn range(this: *mut Self, min: f64, max: f64) -> Type { Type::range_f64(min, max, (*this).zone) }

    #[inline]
    pub unsafe fn union_(this: *mut Self, t1: Type, t2: Type) -> Type { Type::union_(t1, t2, (*this).zone) }

    #[inline]
    pub unsafe fn intersect(this: *mut Self, t1: Type, t2: Type) -> Type { Type::intersect(t1, t2, (*this).zone) }

    #[inline]
    pub unsafe fn fuzz(this: *mut Self, depth: i32) -> Type {
        match RandomNumberGenerator::next_int_with_max((*this).rng, if depth == 0 { 3 } else { 20 }) {
            0 => {
                // bitset
                let n: i32 = (1i32 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1)
                    .wrapping_add(1);
                // Pick a bunch of named bitsets and return their intersection.
                let mut result = Type::any();
                let mut i: i32 = 0;
                let m: i32 = 1i32.wrapping_add(RandomNumberGenerator::next_int_with_max((*this).rng, 3));
                'outer: while i < m {
                    'next: {
                        let mut j = RandomNumberGenerator::next_int_with_max((*this).rng, n);
                        let is = j == 0;
                        j = j.wrapping_sub(1);
                        if is {
                            let tmp = Type::intersect(result, Type::none(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_2 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_2 {
                            let tmp = Type::intersect(result, Type::negative31(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_3 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_3 {
                            let tmp = Type::intersect(result, Type::null(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_4 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_4 {
                            let tmp = Type::intersect(result, Type::undefined(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_5 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_5 {
                            let tmp = Type::intersect(result, Type::boolean(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_6 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_6 {
                            let tmp = Type::intersect(result, Type::unsigned30(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_7 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_7 {
                            let tmp = Type::intersect(result, Type::minus_zero(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_8 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_8 {
                            let tmp = Type::intersect(result, Type::nan(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_9 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_9 {
                            let tmp = Type::intersect(result, Type::symbol(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_10 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_10 {
                            let tmp = Type::intersect(result, Type::internalized_string(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_11 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_11 {
                            let tmp = Type::intersect(result, Type::other_callable(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_12 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_12 {
                            let tmp = Type::intersect(result, Type::other_object(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_13 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_13 {
                            let tmp = Type::intersect(result, Type::other_undetectable(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_14 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_14 {
                            let tmp = Type::intersect(result, Type::callable_proxy(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_15 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_15 {
                            let tmp = Type::intersect(result, Type::other_proxy(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_16 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_16 {
                            let tmp = Type::intersect(result, Type::callable_function(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_17 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_17 {
                            let tmp = Type::intersect(result, Type::class_constructor(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_18 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_18 {
                            let tmp = Type::intersect(result, Type::bound_function(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_19 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_19 {
                            let tmp = Type::intersect(result, Type::other_internal(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_20 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_20 {
                            let tmp = Type::intersect(result, Type::external_pointer(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_21 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_21 {
                            let tmp = Type::intersect(result, Type::array(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_22 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_22 {
                            let tmp = Type::intersect(result, Type::unsigned_bigint63(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_23 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_23 {
                            let tmp = Type::intersect(result, Type::other_unsigned_bigint64(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_24 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_24 {
                            let tmp = Type::intersect(result, Type::negative_bigint63(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_25 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_25 {
                            let tmp = Type::intersect(result, Type::other_bigint(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_26 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_26 {
                            let tmp = Type::intersect(result, Type::wasm_object(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_27 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_27 {
                            let tmp = Type::intersect(result, Type::sandboxed_pointer(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_28 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_28 {
                            let tmp = Type::intersect(result, Type::machine(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_29 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_29 {
                            let tmp = Type::intersect(result, Type::hole(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_30 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_30 {
                            let tmp = Type::intersect(result, Type::string_wrapper(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_31 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_31 {
                            let tmp = Type::intersect(result, Type::typed_array(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_32 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_32 {
                            let tmp = Type::intersect(result, Type::signed31(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_33 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_33 {
                            let tmp = Type::intersect(result, Type::signed32(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_34 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_34 {
                            let tmp = Type::intersect(result, Type::signed32_or_minus_zero(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_35 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_35 {
                            let tmp = Type::intersect(result, Type::signed32_or_minus_zero_or_nan(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_36 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_36 {
                            let tmp = Type::intersect(result, Type::negative32(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_37 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_37 {
                            let tmp = Type::intersect(result, Type::unsigned31(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_38 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_38 {
                            let tmp = Type::intersect(result, Type::unsigned32(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_39 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_39 {
                            let tmp = Type::intersect(result, Type::unsigned32_or_minus_zero(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_40 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_40 {
                            let tmp = Type::intersect(result, Type::unsigned32_or_minus_zero_or_nan(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_41 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_41 {
                            let tmp = Type::intersect(result, Type::integral32(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_42 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_42 {
                            let tmp = Type::intersect(result, Type::integral32_or_minus_zero(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_43 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_43 {
                            let tmp = Type::intersect(result, Type::integral32_or_minus_zero_or_nan(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_44 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_44 {
                            let tmp = Type::intersect(result, Type::plain_number(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_45 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_45 {
                            let tmp = Type::intersect(result, Type::ordered_number(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_46 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_46 {
                            let tmp = Type::intersect(result, Type::minus_zero_or_nan(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_47 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_47 {
                            let tmp = Type::intersect(result, Type::number(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_48 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_48 {
                            let tmp = Type::intersect(result, Type::signed_bigint64(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_49 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_49 {
                            let tmp = Type::intersect(result, Type::unsigned_bigint64(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_50 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_50 {
                            let tmp = Type::intersect(result, Type::bigint(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_51 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_51 {
                            let tmp = Type::intersect(result, Type::numeric(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_52 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_52 {
                            let tmp = Type::intersect(result, Type::string(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_53 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_53 {
                            let tmp = Type::intersect(result, Type::string_or_string_wrapper(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_54 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_54 {
                            let tmp = Type::intersect(result, Type::unique_name(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_55 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_55 {
                            let tmp = Type::intersect(result, Type::name(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_56 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_56 {
                            let tmp = Type::intersect(result, Type::internalized_string_or_null(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_57 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_57 {
                            let tmp = Type::intersect(result, Type::boolean_or_number(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_58 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_58 {
                            let tmp = Type::intersect(result, Type::boolean_or_null_or_number(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_59 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_59 {
                            let tmp = Type::intersect(result, Type::boolean_or_null_or_undefined(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_60 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_60 {
                            let tmp = Type::intersect(result, Type::null_or_number(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_61 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_61 {
                            let tmp = Type::intersect(result, Type::null_or_undefined(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_62 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_62 {
                            let tmp = Type::intersect(result, Type::undetectable(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_63 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_63 {
                            let tmp = Type::intersect(result, Type::number_or_hole(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_64 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_64 {
                            let tmp = Type::intersect(result, Type::number_or_oddball(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_65 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_65 {
                            let tmp = Type::intersect(result, Type::number_or_oddball_or_hole(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_66 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_66 {
                            let tmp = Type::intersect(result, Type::numeric_or_string(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_67 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_67 {
                            let tmp = Type::intersect(result, Type::number_or_undefined(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_68 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_68 {
                            let tmp = Type::intersect(result, Type::number_or_undefined_or_hole(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_69 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_69 {
                            let tmp = Type::intersect(result, Type::plain_primitive(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_70 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_70 {
                            let tmp = Type::intersect(result, Type::non_bigint_primitive(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_71 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_71 {
                            let tmp = Type::intersect(result, Type::primitive(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_72 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_72 {
                            let tmp = Type::intersect(result, Type::other_undetectable_or_undefined(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_73 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_73 {
                            let tmp = Type::intersect(result, Type::proxy(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_74 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_74 {
                            let tmp = Type::intersect(result, Type::array_or_other_object(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_75 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_75 {
                            let tmp = Type::intersect(result, Type::array_or_proxy(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_76 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_76 {
                            let tmp = Type::intersect(result, Type::string_wrapper_or_other_object(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_77 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_77 {
                            let tmp = Type::intersect(result, Type::function(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_78 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_78 {
                            let tmp = Type::intersect(result, Type::detectable_callable(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_79 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_79 {
                            let tmp = Type::intersect(result, Type::callable(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_80 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_80 {
                            let tmp = Type::intersect(result, Type::non_callable(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_81 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_81 {
                            let tmp = Type::intersect(result, Type::non_callable_or_null(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_82 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_82 {
                            let tmp = Type::intersect(result, Type::detectable_object(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_83 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_83 {
                            let tmp = Type::intersect(result, Type::detectable_receiver(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_84 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_84 {
                            let tmp = Type::intersect(result, Type::detectable_receiver_or_null(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_85 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_85 {
                            let tmp = Type::intersect(result, Type::object(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_86 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_86 {
                            let tmp = Type::intersect(result, Type::receiver(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_87 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_87 {
                            let tmp = Type::intersect(result, Type::receiver_or_undefined(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_88 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_88 {
                            let tmp = Type::intersect(result, Type::receiver_or_null(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_89 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_89 {
                            let tmp = Type::intersect(result, Type::receiver_or_null_or_undefined(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_90 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_90 {
                            let tmp = Type::intersect(result, Type::symbol_or_receiver(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_91 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_91 {
                            let tmp = Type::intersect(result, Type::string_or_receiver(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_92 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_92 {
                            let tmp = Type::intersect(result, Type::unique(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_93 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_93 {
                            let tmp = Type::intersect(result, Type::internal(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_94 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_94 {
                            let tmp = Type::intersect(result, Type::non_internal(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_95 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_95 {
                            let tmp = Type::intersect(result, Type::non_bigint(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_96 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_96 {
                            let tmp = Type::intersect(result, Type::non_number(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_97 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_97 {
                            let tmp = Type::intersect(result, Type::string_or_oddball(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_98 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_98 {
                            let tmp = Type::intersect(result, Type::any(), (*this).zone);
                            if Type::is(&raw const tmp, Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                    }
                    i += 1;
                }
                result
            }
            1 => {
                // constant
                let mut i = RandomNumberGenerator::next_int_with_max(
                    (*this).rng,
                    VectorObjectHandle::size(&raw const (*this).values) as i32,
                );
                if is_heap_number((*VectorObjectHandle::index_mut(&raw mut (*this).values, i as usize)).deref_object())
                {
                    return Type::constant(
                        HeapNumber::value(
                            cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(
                                (*VectorObjectHandle::index_mut(&raw mut (*this).values, i as usize)).deref_object(),
                            )
                            .arrow(),
                        ),
                        (*this).zone,
                    );
                }
                Type::constant_js_heap_broker(
                    Self::js_heap_broker(this),
                    *VectorObjectHandle::index_mut(&raw mut (*this).values, i as usize),
                    (*this).zone,
                )
            }
            2 => {
                // range
                let mut i = RandomNumberGenerator::next_int_with_max(
                    (*this).rng,
                    DirectHandleVector::<Object>::size(&raw const (*this).integers) as i32,
                );
                let mut j = RandomNumberGenerator::next_int_with_max(
                    (*this).rng,
                    DirectHandleVector::<Object>::size(&raw const (*this).integers) as i32,
                );
                let mut min = Object::number_value_object(
                    (*DirectHandleVector::<Object>::index_mut(&raw mut (*this).integers, i as usize)).deref_object(),
                );
                let mut max = Object::number_value_object(
                    (*DirectHandleVector::<Object>::index_mut(&raw mut (*this).integers, j as usize)).deref_object(),
                );
                if min > max {
                    swap_mut::<f64>(&raw mut min, &raw mut max);
                }
                Type::range_f64(min, max, (*this).zone)
            }
            _ => {
                // union
                let n = RandomNumberGenerator::next_int_with_max((*this).rng, 10);
                let mut type_ = (*this).none;
                for _ in 0..n {
                    let operand = Self::fuzz(this, depth.wrapping_sub(1));
                    type_ = Type::union_(type_, operand, (*this).zone);
                }
                type_
            }
        }
    }

    #[inline]
    pub unsafe fn js_heap_broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*this).js_heap_broker }

    #[inline]
    pub unsafe fn canonical_handle<T: Copy, T_2: Copy>(this: *mut Self, object: T) -> Handle<T_2>
    where
        JSHeapBroker: CanonicalPersistentHandle<T, T_2>,
    {
        <JSHeapBroker as CanonicalPersistentHandle<T, T_2>>::canonical_persistent_handle(
            &raw mut (*this).js_heap_broker,
            object,
        )
    }

    #[inline]
    pub unsafe fn canonical_handle_handle<T: Copy>(this: *mut Self, handle: Handle<T>) -> Handle<T> {
        Self::canonical_handle::<Tagged<T>, T>(this, handle.deref())
    }
}
