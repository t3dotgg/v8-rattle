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
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalPersistentHandlesScope;
use crate::lib::utility::swap_mut;
use crate::lib::vector::{VectorObjectHandle, vector};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::common::globals::{AllocationType, NewJSObjectType};
use crate::src::compiler::js_heap_broker::{
    CurrentHeapBrokerScope, FindOrCreateCanonicalPersistentHandle, JSHeapBroker, JSHeapBrokerScopeForTesting,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::numbers::conversions::is_minus_zero;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::is_heap_number;
use crate::src::objects::hole::Hole;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub integers: DirectHandleVector<Object, Handle<Object>>,
    pub zone: Ptr<Zone>,
    pub js_heap_broker: JSHeapBroker,
    pub js_heap_broker_scope: JSHeapBrokerScopeForTesting,
    pub persistent_scope: OptionalPersistentHandlesScope,
    pub current_broker: CurrentHeapBrokerScope,
    pub rng: Ptr<RandomNumberGenerator>,
}

impl Types {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, mut isolate: Ptr<Isolate>, rng: Ptr<RandomNumberGenerator>) {
        self.m().none = Type::new();
        self.m().negative31 = Type::new();
        self.m().null = Type::new();
        self.m().undefined = Type::new();
        self.m().boolean = Type::new();
        self.m().unsigned30 = Type::new();
        self.m().minus_zero = Type::new();
        self.m().nan = Type::new();
        self.m().symbol = Type::new();
        self.m().internalized_string = Type::new();
        self.m().other_callable = Type::new();
        self.m().other_object = Type::new();
        self.m().other_undetectable = Type::new();
        self.m().callable_proxy = Type::new();
        self.m().other_proxy = Type::new();
        self.m().callable_function = Type::new();
        self.m().class_constructor = Type::new();
        self.m().bound_function = Type::new();
        self.m().other_internal = Type::new();
        self.m().external_pointer = Type::new();
        self.m().array = Type::new();
        self.m().unsigned_bigint63 = Type::new();
        self.m().other_unsigned_bigint64 = Type::new();
        self.m().negative_bigint63 = Type::new();
        self.m().other_bigint = Type::new();
        self.m().wasm_object = Type::new();
        self.m().sandboxed_pointer = Type::new();
        self.m().machine = Type::new();
        self.m().hole = Type::new();
        self.m().string_wrapper = Type::new();
        self.m().typed_array = Type::new();
        self.m().signed31 = Type::new();
        self.m().signed32 = Type::new();
        self.m().signed32_or_minus_zero = Type::new();
        self.m().signed32_or_minus_zero_or_nan = Type::new();
        self.m().negative32 = Type::new();
        self.m().unsigned31 = Type::new();
        self.m().unsigned32 = Type::new();
        self.m().unsigned32_or_minus_zero = Type::new();
        self.m().unsigned32_or_minus_zero_or_nan = Type::new();
        self.m().integral32 = Type::new();
        self.m().integral32_or_minus_zero = Type::new();
        self.m().integral32_or_minus_zero_or_nan = Type::new();
        self.m().plain_number = Type::new();
        self.m().ordered_number = Type::new();
        self.m().minus_zero_or_nan = Type::new();
        self.m().number = Type::new();
        self.m().signed_bigint64 = Type::new();
        self.m().unsigned_bigint64 = Type::new();
        self.m().bigint = Type::new();
        self.m().numeric = Type::new();
        self.m().string = Type::new();
        self.m().string_or_string_wrapper = Type::new();
        self.m().unique_name = Type::new();
        self.m().name = Type::new();
        self.m().internalized_string_or_null = Type::new();
        self.m().boolean_or_number = Type::new();
        self.m().boolean_or_null_or_number = Type::new();
        self.m().boolean_or_null_or_undefined = Type::new();
        self.m().null_or_number = Type::new();
        self.m().null_or_undefined = Type::new();
        self.m().undetectable = Type::new();
        self.m().number_or_hole = Type::new();
        self.m().number_or_oddball = Type::new();
        self.m().number_or_oddball_or_hole = Type::new();
        self.m().numeric_or_string = Type::new();
        self.m().number_or_undefined = Type::new();
        self.m().number_or_undefined_or_hole = Type::new();
        self.m().plain_primitive = Type::new();
        self.m().non_bigint_primitive = Type::new();
        self.m().primitive = Type::new();
        self.m().other_undetectable_or_undefined = Type::new();
        self.m().proxy = Type::new();
        self.m().array_or_other_object = Type::new();
        self.m().array_or_proxy = Type::new();
        self.m().string_wrapper_or_other_object = Type::new();
        self.m().function = Type::new();
        self.m().detectable_callable = Type::new();
        self.m().callable = Type::new();
        self.m().non_callable = Type::new();
        self.m().non_callable_or_null = Type::new();
        self.m().detectable_object = Type::new();
        self.m().detectable_receiver = Type::new();
        self.m().detectable_receiver_or_null = Type::new();
        self.m().object = Type::new();
        self.m().receiver = Type::new();
        self.m().receiver_or_undefined = Type::new();
        self.m().receiver_or_null = Type::new();
        self.m().receiver_or_null_or_undefined = Type::new();
        self.m().symbol_or_receiver = Type::new();
        self.m().string_or_receiver = Type::new();
        self.m().unique = Type::new();
        self.m().internal = Type::new();
        self.m().non_internal = Type::new();
        self.m().non_bigint = Type::new();
        self.m().non_number = Type::new();
        self.m().string_or_oddball = Type::new();
        self.m().any = Type::new();
        self.m().signed_small = Type::new();
        self.m().unsigned_small = Type::new();
        self.m().smi_constant = Type::new();
        self.m().signed32_constant = Type::new();
        self.m().object_constant1 = Type::new();
        self.m().object_constant2 = Type::new();
        self.m().array_constant = Type::new();
        self.m().uninitialized_constant = Type::new();
        self.m().integer = Type::new();
        self.m().types = vector::<Type, allocator<Type>>::new();
        self.m().values = VectorObjectHandle::new();
        self.m().integers = DirectHandleVector::<Object, Handle<Object>>::new(isolate);
        self.m().zone = zone;
        self.js_heap_broker.construct(isolate, zone);
        self.m().js_heap_broker_scope =
            JSHeapBrokerScopeForTesting::with_isolate(self.js_heap_broker.p(), isolate, zone);
        self.m().persistent_scope = OptionalPersistentHandlesScope::new();
        _ = CurrentHeapBrokerScope::new(self.js_heap_broker.p());
        self.m().rng = rng;
        self.m().none = Type::none();
        self.types.push_back_copy(self.none);
        self.m().negative31 = Type::negative31();
        self.types.push_back_copy(self.negative31);
        self.m().null = Type::null();
        self.types.push_back_copy(self.null);
        self.m().undefined = Type::undefined();
        self.types.push_back_copy(self.undefined);
        self.m().boolean = Type::boolean();
        self.types.push_back_copy(self.boolean);
        self.m().unsigned30 = Type::unsigned30();
        self.types.push_back_copy(self.unsigned30);
        self.m().minus_zero = Type::minus_zero();
        self.types.push_back_copy(self.minus_zero);
        self.m().nan = Type::nan();
        self.types.push_back_copy(self.nan);
        self.m().symbol = Type::symbol();
        self.types.push_back_copy(self.symbol);
        self.m().internalized_string = Type::internalized_string();
        self.types.push_back_copy(self.internalized_string);
        self.m().other_callable = Type::other_callable();
        self.types.push_back_copy(self.other_callable);
        self.m().other_object = Type::other_object();
        self.types.push_back_copy(self.other_object);
        self.m().other_undetectable = Type::other_undetectable();
        self.types.push_back_copy(self.other_undetectable);
        self.m().callable_proxy = Type::callable_proxy();
        self.types.push_back_copy(self.callable_proxy);
        self.m().other_proxy = Type::other_proxy();
        self.types.push_back_copy(self.other_proxy);
        self.m().callable_function = Type::callable_function();
        self.types.push_back_copy(self.callable_function);
        self.m().class_constructor = Type::class_constructor();
        self.types.push_back_copy(self.class_constructor);
        self.m().bound_function = Type::bound_function();
        self.types.push_back_copy(self.bound_function);
        self.m().other_internal = Type::other_internal();
        self.types.push_back_copy(self.other_internal);
        self.m().external_pointer = Type::external_pointer();
        self.types.push_back_copy(self.external_pointer);
        self.m().array = Type::array();
        self.types.push_back_copy(self.array);
        self.m().unsigned_bigint63 = Type::unsigned_bigint63();
        self.types.push_back_copy(self.unsigned_bigint63);
        self.m().other_unsigned_bigint64 = Type::other_unsigned_bigint64();
        self.types.push_back_copy(self.other_unsigned_bigint64);
        self.m().negative_bigint63 = Type::negative_bigint63();
        self.types.push_back_copy(self.negative_bigint63);
        self.m().other_bigint = Type::other_bigint();
        self.types.push_back_copy(self.other_bigint);
        self.m().wasm_object = Type::wasm_object();
        self.types.push_back_copy(self.wasm_object);
        self.m().sandboxed_pointer = Type::sandboxed_pointer();
        self.types.push_back_copy(self.sandboxed_pointer);
        self.m().machine = Type::machine();
        self.types.push_back_copy(self.machine);
        self.m().hole = Type::hole();
        self.types.push_back_copy(self.hole);
        self.m().string_wrapper = Type::string_wrapper();
        self.types.push_back_copy(self.string_wrapper);
        self.m().typed_array = Type::typed_array();
        self.types.push_back_copy(self.typed_array);
        self.m().signed31 = Type::signed31();
        self.types.push_back_copy(self.signed31);
        self.m().signed32 = Type::signed32();
        self.types.push_back_copy(self.signed32);
        self.m().signed32_or_minus_zero = Type::signed32_or_minus_zero();
        self.types.push_back_copy(self.signed32_or_minus_zero);
        self.m().signed32_or_minus_zero_or_nan = Type::signed32_or_minus_zero_or_nan();
        self.types.push_back_copy(self.signed32_or_minus_zero_or_nan);
        self.m().negative32 = Type::negative32();
        self.types.push_back_copy(self.negative32);
        self.m().unsigned31 = Type::unsigned31();
        self.types.push_back_copy(self.unsigned31);
        self.m().unsigned32 = Type::unsigned32();
        self.types.push_back_copy(self.unsigned32);
        self.m().unsigned32_or_minus_zero = Type::unsigned32_or_minus_zero();
        self.types.push_back_copy(self.unsigned32_or_minus_zero);
        self.m().unsigned32_or_minus_zero_or_nan = Type::unsigned32_or_minus_zero_or_nan();
        self.types.push_back_copy(self.unsigned32_or_minus_zero_or_nan);
        self.m().integral32 = Type::integral32();
        self.types.push_back_copy(self.integral32);
        self.m().integral32_or_minus_zero = Type::integral32_or_minus_zero();
        self.types.push_back_copy(self.integral32_or_minus_zero);
        self.m().integral32_or_minus_zero_or_nan = Type::integral32_or_minus_zero_or_nan();
        self.types.push_back_copy(self.integral32_or_minus_zero_or_nan);
        self.m().plain_number = Type::plain_number();
        self.types.push_back_copy(self.plain_number);
        self.m().ordered_number = Type::ordered_number();
        self.types.push_back_copy(self.ordered_number);
        self.m().minus_zero_or_nan = Type::minus_zero_or_nan();
        self.types.push_back_copy(self.minus_zero_or_nan);
        self.m().number = Type::number();
        self.types.push_back_copy(self.number);
        self.m().signed_bigint64 = Type::signed_bigint64();
        self.types.push_back_copy(self.signed_bigint64);
        self.m().unsigned_bigint64 = Type::unsigned_bigint64();
        self.types.push_back_copy(self.unsigned_bigint64);
        self.m().bigint = Type::bigint();
        self.types.push_back_copy(self.bigint);
        self.m().numeric = Type::numeric();
        self.types.push_back_copy(self.numeric);
        self.m().string = Type::string();
        self.types.push_back_copy(self.string);
        self.m().string_or_string_wrapper = Type::string_or_string_wrapper();
        self.types.push_back_copy(self.string_or_string_wrapper);
        self.m().unique_name = Type::unique_name();
        self.types.push_back_copy(self.unique_name);
        self.m().name = Type::name();
        self.types.push_back_copy(self.name);
        self.m().internalized_string_or_null = Type::internalized_string_or_null();
        self.types.push_back_copy(self.internalized_string_or_null);
        self.m().boolean_or_number = Type::boolean_or_number();
        self.types.push_back_copy(self.boolean_or_number);
        self.m().boolean_or_null_or_number = Type::boolean_or_null_or_number();
        self.types.push_back_copy(self.boolean_or_null_or_number);
        self.m().boolean_or_null_or_undefined = Type::boolean_or_null_or_undefined();
        self.types.push_back_copy(self.boolean_or_null_or_undefined);
        self.m().null_or_number = Type::null_or_number();
        self.types.push_back_copy(self.null_or_number);
        self.m().null_or_undefined = Type::null_or_undefined();
        self.types.push_back_copy(self.null_or_undefined);
        self.m().undetectable = Type::undetectable();
        self.types.push_back_copy(self.undetectable);
        self.m().number_or_hole = Type::number_or_hole();
        self.types.push_back_copy(self.number_or_hole);
        self.m().number_or_oddball = Type::number_or_oddball();
        self.types.push_back_copy(self.number_or_oddball);
        self.m().number_or_oddball_or_hole = Type::number_or_oddball_or_hole();
        self.types.push_back_copy(self.number_or_oddball_or_hole);
        self.m().numeric_or_string = Type::numeric_or_string();
        self.types.push_back_copy(self.numeric_or_string);
        self.m().number_or_undefined = Type::number_or_undefined();
        self.types.push_back_copy(self.number_or_undefined);
        self.m().number_or_undefined_or_hole = Type::number_or_undefined_or_hole();
        self.types.push_back_copy(self.number_or_undefined_or_hole);
        self.m().plain_primitive = Type::plain_primitive();
        self.types.push_back_copy(self.plain_primitive);
        self.m().non_bigint_primitive = Type::non_bigint_primitive();
        self.types.push_back_copy(self.non_bigint_primitive);
        self.m().primitive = Type::primitive();
        self.types.push_back_copy(self.primitive);
        self.m().other_undetectable_or_undefined = Type::other_undetectable_or_undefined();
        self.types.push_back_copy(self.other_undetectable_or_undefined);
        self.m().proxy = Type::proxy();
        self.types.push_back_copy(self.proxy);
        self.m().array_or_other_object = Type::array_or_other_object();
        self.types.push_back_copy(self.array_or_other_object);
        self.m().array_or_proxy = Type::array_or_proxy();
        self.types.push_back_copy(self.array_or_proxy);
        self.m().string_wrapper_or_other_object = Type::string_wrapper_or_other_object();
        self.types.push_back_copy(self.string_wrapper_or_other_object);
        self.m().function = Type::function();
        self.types.push_back_copy(self.function);
        self.m().detectable_callable = Type::detectable_callable();
        self.types.push_back_copy(self.detectable_callable);
        self.m().callable = Type::callable();
        self.types.push_back_copy(self.callable);
        self.m().non_callable = Type::non_callable();
        self.types.push_back_copy(self.non_callable);
        self.m().non_callable_or_null = Type::non_callable_or_null();
        self.types.push_back_copy(self.non_callable_or_null);
        self.m().detectable_object = Type::detectable_object();
        self.types.push_back_copy(self.detectable_object);
        self.m().detectable_receiver = Type::detectable_receiver();
        self.types.push_back_copy(self.detectable_receiver);
        self.m().detectable_receiver_or_null = Type::detectable_receiver_or_null();
        self.types.push_back_copy(self.detectable_receiver_or_null);
        self.m().object = Type::object();
        self.types.push_back_copy(self.object);
        self.m().receiver = Type::receiver();
        self.types.push_back_copy(self.receiver);
        self.m().receiver_or_undefined = Type::receiver_or_undefined();
        self.types.push_back_copy(self.receiver_or_undefined);
        self.m().receiver_or_null = Type::receiver_or_null();
        self.types.push_back_copy(self.receiver_or_null);
        self.m().receiver_or_null_or_undefined = Type::receiver_or_null_or_undefined();
        self.types.push_back_copy(self.receiver_or_null_or_undefined);
        self.m().symbol_or_receiver = Type::symbol_or_receiver();
        self.types.push_back_copy(self.symbol_or_receiver);
        self.m().string_or_receiver = Type::string_or_receiver();
        self.types.push_back_copy(self.string_or_receiver);
        self.m().unique = Type::unique();
        self.types.push_back_copy(self.unique);
        self.m().internal = Type::internal();
        self.types.push_back_copy(self.internal);
        self.m().non_internal = Type::non_internal();
        self.types.push_back_copy(self.non_internal);
        self.m().non_bigint = Type::non_bigint();
        self.types.push_back_copy(self.non_bigint);
        self.m().non_number = Type::non_number();
        self.types.push_back_copy(self.non_number);
        self.m().string_or_oddball = Type::string_or_oddball();
        self.types.push_back_copy(self.string_or_oddball);
        self.m().any = Type::any();
        self.types.push_back_copy(self.any);
        if !PersistentHandlesScope::is_active(isolate) {
            self.persistent_scope.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
        }
        self.m().signed_small = Type::signed_small();
        self.m().unsigned_small = Type::unsigned_small();
        let object_map = <DirectHandle<Map>>::from_handle(self.canonical_handle_handle(
            isolate.factory().new_contextful_map_for_current_context(
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                AllocationType::Map,
            ),
        ));
        let smi = self.canonical_handle(Smi::from_int(666));
        let boxed_smi = self.canonical_handle_handle(isolate.factory().new_heap_number_young(666.0));
        let signed32 = self.canonical_handle_handle(isolate.factory().new_heap_number_young(1073741824.0));
        let float1 = self.canonical_handle_handle(isolate.factory().new_heap_number_young(1.53));
        let float2 = self.canonical_handle_handle(isolate.factory().new_heap_number_young(0.53));
        // float3 is identical to float1 in order to test that other_number_constant
        // types are equal by double value and not by handle pointer value.
        let float3 = self.canonical_handle_handle(isolate.factory().new_heap_number_young(1.53));
        let object1 = self.canonical_handle_handle(isolate.factory().new_js_object_from_map(
            object_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let object2 = self.canonical_handle_handle(isolate.factory().new_js_object_from_map(
            object_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let array = self.canonical_handle_handle(isolate.factory().new_js_array(
            20,
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        ));
        let uninitialized = Handle_2::<Hole>::from_handle(isolate.factory().uninitialized_value());
        let undefined = Handle_2::<Oddball>::from_handle(isolate.factory().undefined_value());
        let nan = isolate.factory().nan_value();
        let the_hole_value = Handle_2::<Hole>::from_handle(isolate.factory().the_hole_value());
        self.m().smi_constant =
            Type::constant_js_heap_broker(self.js_heap_broker(), Handle::from_handle_smi(smi), zone);
        self.m().signed32_constant = Type::constant(signed32.value(), zone);
        self.m().object_constant1 =
            Type::constant_js_heap_broker(self.js_heap_broker(), Handle::from_handle(object1), zone);
        self.m().object_constant2 =
            Type::constant_js_heap_broker(self.js_heap_broker(), Handle::from_handle(object2), zone);
        self.m().array_constant =
            Type::constant_js_heap_broker(self.js_heap_broker(), Handle::from_handle(array), zone);
        self.m().uninitialized_constant =
            Type::constant_js_heap_broker(self.js_heap_broker(), Handle::from_handle(uninitialized), zone);
        self.values.push_back_move(Handle::<Object>::from_handle_smi(smi));
        self.values.push_back_move(Handle::<Object>::from_handle(boxed_smi));
        self.values.push_back_move(Handle::<Object>::from_handle(signed32));
        self.values.push_back_move(Handle::<Object>::from_handle(object1));
        self.values.push_back_move(Handle::<Object>::from_handle(object2));
        self.values.push_back_move(Handle::<Object>::from_handle(array));
        self.values.push_back_move(Handle::<Object>::from_handle(uninitialized));
        self.values.push_back_move(Handle::<Object>::from_handle(undefined));
        self.values.push_back_move(Handle::<Object>::from_handle(nan));
        self.values.push_back_move(Handle::<Object>::from_handle(the_hole_value));
        self.values.push_back_move(Handle::<Object>::from_handle(float1));
        self.values.push_back_move(Handle::<Object>::from_handle(float2));
        self.values.push_back_move(Handle::<Object>::from_handle(float3));
        self.values.push_back_move(Handle::<Object>::from_handle(isolate.factory().empty_string()));
        self.values.push_back_move(Handle::<Object>::from_handle(self.canonical_handle_handle(
            isolate.factory().new_string_from_static_chars::<46>(
                Ptr::new(rt::literal(b"I'm a little string value, short and stout...\0")),
                AllocationType::Young,
            ),
        )));
        self.values.push_back_move(Handle::<Object>::from_handle(self.canonical_handle_handle(
            isolate.factory().new_string_from_static_chars::<53>(
                Ptr::new(rt::literal(b"Ask not for whom the typer types; it types for thee.\0")),
                AllocationType::Young,
            ),
        )));
        for obj in rt::values(self.values.begin_mut().__i, self.values.end_mut().__i) {
            self.types.push_back_move(Type::constant_js_heap_broker(self.js_heap_broker(), obj, zone));
        }
        self.integers.push_back(DirectHandle::<Object, Handle<Object>>::from_handle_number(
            isolate.factory().new_number_young(-f64::INFINITY),
        ));
        self.integers.push_back(DirectHandle::<Object, Handle<Object>>::from_handle_number(
            isolate.factory().new_number_young(f64::INFINITY),
        ));
        self.integers.push_back(DirectHandle::<Object, Handle<Object>>::from_handle_number(
            isolate.factory().new_number_young(self.rng.next_int_with_max(10).wrapping_neg() as f64),
        ));
        self.integers.push_back(DirectHandle::<Object, Handle<Object>>::from_handle_number(
            isolate.factory().new_number_young(self.rng.next_int_with_max(10) as f64),
        ));
        for _ in 0..10i32 {
            let mut x = self.rng.next_int() as f64;
            self.integers.push_back(DirectHandle::<Object, Handle<Object>>::from_handle_number(
                isolate.factory().new_number_young(x),
            ));
            x *= self.rng.next_int() as f64;
            if !is_minus_zero(x) {
                self.integers.push_back(DirectHandle::<Object, Handle<Object>>::from_handle_number(
                    isolate.factory().new_number_young(x),
                ));
            }
        }
        self.m().integer = Type::range_f64(-f64::INFINITY, f64::INFINITY, zone);
        for _ in 0..30i32 {
            self.types.push_back_move(self.fuzz(4));
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.persistent_scope.to_bool() {
            Ptr::to(&mut rt::scoped(self.persistent_scope.arrow_mut_2().detach()).0);
        }
        self.persistent_scope.destroy();
        self.js_heap_broker_scope.destroy();
        self.js_heap_broker.destroy();
        self.integers.destroy();
        self.values.destroy();
        self.types.destroy();
    }

    #[inline]
    pub unsafe fn constant(&self, value: f64) -> Type { Type::constant(value, self.zone) }

    #[inline]
    pub unsafe fn constant_object(&self, value: Handle<Object>) -> Type {
        Type::constant_js_heap_broker(self.js_heap_broker(), value, self.zone)
    }

    #[inline]
    pub unsafe fn range(&self, min: f64, max: f64) -> Type { Type::range_f64(min, max, self.zone) }

    #[inline]
    pub unsafe fn union_(&self, t1: Type, t2: Type) -> Type { Type::union_(t1, t2, self.zone) }

    #[inline]
    pub unsafe fn intersect(&self, t1: Type, t2: Type) -> Type { Type::intersect(t1, t2, self.zone) }

    #[inline]
    pub unsafe fn fuzz(&self, depth: i32) -> Type {
        match self.rng.next_int_with_max(if depth == 0 { 3 } else { 20 }) {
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
                let m: i32 = 1i32.wrapping_add(self.rng.next_int_with_max(3));
                'outer: while i < m {
                    'next: {
                        let mut j = self.rng.next_int_with_max(n);
                        let is = j == 0;
                        j = j.wrapping_sub(1);
                        if is {
                            let tmp = Type::intersect(result, Type::none(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_2 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_2 {
                            let tmp = Type::intersect(result, Type::negative31(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_3 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_3 {
                            let tmp = Type::intersect(result, Type::null(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_4 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_4 {
                            let tmp = Type::intersect(result, Type::undefined(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_5 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_5 {
                            let tmp = Type::intersect(result, Type::boolean(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_6 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_6 {
                            let tmp = Type::intersect(result, Type::unsigned30(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_7 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_7 {
                            let tmp = Type::intersect(result, Type::minus_zero(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_8 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_8 {
                            let tmp = Type::intersect(result, Type::nan(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_9 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_9 {
                            let tmp = Type::intersect(result, Type::symbol(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_10 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_10 {
                            let tmp = Type::intersect(result, Type::internalized_string(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_11 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_11 {
                            let tmp = Type::intersect(result, Type::other_callable(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_12 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_12 {
                            let tmp = Type::intersect(result, Type::other_object(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_13 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_13 {
                            let tmp = Type::intersect(result, Type::other_undetectable(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_14 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_14 {
                            let tmp = Type::intersect(result, Type::callable_proxy(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_15 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_15 {
                            let tmp = Type::intersect(result, Type::other_proxy(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_16 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_16 {
                            let tmp = Type::intersect(result, Type::callable_function(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_17 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_17 {
                            let tmp = Type::intersect(result, Type::class_constructor(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_18 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_18 {
                            let tmp = Type::intersect(result, Type::bound_function(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_19 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_19 {
                            let tmp = Type::intersect(result, Type::other_internal(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_20 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_20 {
                            let tmp = Type::intersect(result, Type::external_pointer(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_21 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_21 {
                            let tmp = Type::intersect(result, Type::array(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_22 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_22 {
                            let tmp = Type::intersect(result, Type::unsigned_bigint63(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_23 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_23 {
                            let tmp = Type::intersect(result, Type::other_unsigned_bigint64(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_24 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_24 {
                            let tmp = Type::intersect(result, Type::negative_bigint63(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_25 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_25 {
                            let tmp = Type::intersect(result, Type::other_bigint(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_26 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_26 {
                            let tmp = Type::intersect(result, Type::wasm_object(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_27 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_27 {
                            let tmp = Type::intersect(result, Type::sandboxed_pointer(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_28 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_28 {
                            let tmp = Type::intersect(result, Type::machine(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_29 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_29 {
                            let tmp = Type::intersect(result, Type::hole(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_30 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_30 {
                            let tmp = Type::intersect(result, Type::string_wrapper(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_31 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_31 {
                            let tmp = Type::intersect(result, Type::typed_array(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_32 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_32 {
                            let tmp = Type::intersect(result, Type::signed31(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_33 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_33 {
                            let tmp = Type::intersect(result, Type::signed32(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_34 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_34 {
                            let tmp = Type::intersect(result, Type::signed32_or_minus_zero(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_35 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_35 {
                            let tmp = Type::intersect(result, Type::signed32_or_minus_zero_or_nan(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_36 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_36 {
                            let tmp = Type::intersect(result, Type::negative32(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_37 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_37 {
                            let tmp = Type::intersect(result, Type::unsigned31(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_38 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_38 {
                            let tmp = Type::intersect(result, Type::unsigned32(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_39 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_39 {
                            let tmp = Type::intersect(result, Type::unsigned32_or_minus_zero(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_40 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_40 {
                            let tmp = Type::intersect(result, Type::unsigned32_or_minus_zero_or_nan(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_41 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_41 {
                            let tmp = Type::intersect(result, Type::integral32(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_42 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_42 {
                            let tmp = Type::intersect(result, Type::integral32_or_minus_zero(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_43 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_43 {
                            let tmp = Type::intersect(result, Type::integral32_or_minus_zero_or_nan(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_44 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_44 {
                            let tmp = Type::intersect(result, Type::plain_number(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_45 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_45 {
                            let tmp = Type::intersect(result, Type::ordered_number(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_46 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_46 {
                            let tmp = Type::intersect(result, Type::minus_zero_or_nan(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_47 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_47 {
                            let tmp = Type::intersect(result, Type::number(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_48 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_48 {
                            let tmp = Type::intersect(result, Type::signed_bigint64(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_49 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_49 {
                            let tmp = Type::intersect(result, Type::unsigned_bigint64(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_50 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_50 {
                            let tmp = Type::intersect(result, Type::bigint(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_51 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_51 {
                            let tmp = Type::intersect(result, Type::numeric(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_52 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_52 {
                            let tmp = Type::intersect(result, Type::string(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_53 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_53 {
                            let tmp = Type::intersect(result, Type::string_or_string_wrapper(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_54 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_54 {
                            let tmp = Type::intersect(result, Type::unique_name(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_55 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_55 {
                            let tmp = Type::intersect(result, Type::name(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_56 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_56 {
                            let tmp = Type::intersect(result, Type::internalized_string_or_null(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_57 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_57 {
                            let tmp = Type::intersect(result, Type::boolean_or_number(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_58 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_58 {
                            let tmp = Type::intersect(result, Type::boolean_or_null_or_number(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_59 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_59 {
                            let tmp = Type::intersect(result, Type::boolean_or_null_or_undefined(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_60 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_60 {
                            let tmp = Type::intersect(result, Type::null_or_number(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_61 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_61 {
                            let tmp = Type::intersect(result, Type::null_or_undefined(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_62 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_62 {
                            let tmp = Type::intersect(result, Type::undetectable(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_63 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_63 {
                            let tmp = Type::intersect(result, Type::number_or_hole(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_64 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_64 {
                            let tmp = Type::intersect(result, Type::number_or_oddball(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_65 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_65 {
                            let tmp = Type::intersect(result, Type::number_or_oddball_or_hole(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_66 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_66 {
                            let tmp = Type::intersect(result, Type::numeric_or_string(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_67 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_67 {
                            let tmp = Type::intersect(result, Type::number_or_undefined(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_68 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_68 {
                            let tmp = Type::intersect(result, Type::number_or_undefined_or_hole(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_69 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_69 {
                            let tmp = Type::intersect(result, Type::plain_primitive(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_70 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_70 {
                            let tmp = Type::intersect(result, Type::non_bigint_primitive(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_71 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_71 {
                            let tmp = Type::intersect(result, Type::primitive(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_72 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_72 {
                            let tmp = Type::intersect(result, Type::other_undetectable_or_undefined(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_73 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_73 {
                            let tmp = Type::intersect(result, Type::proxy(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_74 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_74 {
                            let tmp = Type::intersect(result, Type::array_or_other_object(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_75 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_75 {
                            let tmp = Type::intersect(result, Type::array_or_proxy(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_76 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_76 {
                            let tmp = Type::intersect(result, Type::string_wrapper_or_other_object(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_77 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_77 {
                            let tmp = Type::intersect(result, Type::function(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_78 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_78 {
                            let tmp = Type::intersect(result, Type::detectable_callable(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_79 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_79 {
                            let tmp = Type::intersect(result, Type::callable(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_80 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_80 {
                            let tmp = Type::intersect(result, Type::non_callable(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_81 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_81 {
                            let tmp = Type::intersect(result, Type::non_callable_or_null(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_82 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_82 {
                            let tmp = Type::intersect(result, Type::detectable_object(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_83 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_83 {
                            let tmp = Type::intersect(result, Type::detectable_receiver(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_84 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_84 {
                            let tmp = Type::intersect(result, Type::detectable_receiver_or_null(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_85 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_85 {
                            let tmp = Type::intersect(result, Type::object(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_86 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_86 {
                            let tmp = Type::intersect(result, Type::receiver(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_87 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_87 {
                            let tmp = Type::intersect(result, Type::receiver_or_undefined(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_88 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_88 {
                            let tmp = Type::intersect(result, Type::receiver_or_null(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_89 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_89 {
                            let tmp = Type::intersect(result, Type::receiver_or_null_or_undefined(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_90 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_90 {
                            let tmp = Type::intersect(result, Type::symbol_or_receiver(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_91 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_91 {
                            let tmp = Type::intersect(result, Type::string_or_receiver(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_92 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_92 {
                            let tmp = Type::intersect(result, Type::unique(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_93 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_93 {
                            let tmp = Type::intersect(result, Type::internal(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_94 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_94 {
                            let tmp = Type::intersect(result, Type::non_internal(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_95 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_95 {
                            let tmp = Type::intersect(result, Type::non_bigint(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_96 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_96 {
                            let tmp = Type::intersect(result, Type::non_number(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_97 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_97 {
                            let tmp = Type::intersect(result, Type::string_or_oddball(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
                                break 'outer;
                            } else {
                                result = tmp;
                                break 'next;
                            }
                        }
                        let is_98 = j == 0;
                        j = j.wrapping_sub(1);
                        if is_98 {
                            let tmp = Type::intersect(result, Type::any(), self.zone);
                            if tmp.is(Type::none()) && i != 0 {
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
                let mut i = self.rng.next_int_with_max(self.values.size() as i32);
                if is_heap_number((*self.values.index_mut(i as usize)).deref_object()) {
                    return Type::constant(
                        cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(
                            (*self.values.index_mut(i as usize)).deref_object(),
                        )
                        .value(),
                        self.zone,
                    );
                }
                Type::constant_js_heap_broker(self.js_heap_broker(), *self.values.index_mut(i as usize), self.zone)
            }
            2 => {
                // range
                let mut i = self.rng.next_int_with_max(self.integers.size() as i32);
                let mut j = self.rng.next_int_with_max(self.integers.size() as i32);
                let mut min = Object::number_value_object((*self.integers.index_mut(i as usize)).deref_object());
                let mut max = Object::number_value_object((*self.integers.index_mut(j as usize)).deref_object());
                if min > max {
                    swap_mut(min.p(), max.p());
                }
                Type::range_f64(min, max, self.zone)
            }
            _ => {
                // union
                let n = self.rng.next_int_with_max(10);
                let mut type_ = self.none;
                for _ in 0..n {
                    let operand = self.fuzz(depth.wrapping_sub(1));
                    type_ = Type::union_(type_, operand, self.zone);
                }
                type_
            }
        }
    }

    #[inline]
    pub unsafe fn js_heap_broker(&self) -> Ptr<JSHeapBroker> { self.js_heap_broker.p() }

    #[inline]
    pub unsafe fn canonical_handle<T_2: Copy, T: Copy, U: Copy>(&self, object: T) -> U
    where
        JSHeapBroker: FindOrCreateCanonicalPersistentHandle<T, U, T_2>,
    {
        self.js_heap_broker.canonical_persistent_handle::<T_2, T, U>(object)
    }

    #[inline]
    pub unsafe fn canonical_handle_handle<T: Copy>(&self, handle: Handle_2<T>) -> Handle_2<T> {
        self.canonical_handle::<T, _, Handle_2<T>>(handle.deref())
    }
}
